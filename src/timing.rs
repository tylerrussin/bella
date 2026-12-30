mod metadata;

use crate::{
    app::{App, CaptureMode, DemoConfig},
    presentation::{Change, Presentation, Size},
    renderer::Extent,
    replay::{self, Assets},
};
use metadata::Metadata;
pub(crate) use metadata::SurfaceFingerprint;
#[cfg(test)]
pub(crate) use metadata::selection_overrides;
use std::{
    fs::{self, File, OpenOptions},
    io::{self, BufWriter, Write},
    path::PathBuf,
    time::{Duration, Instant},
};
use winit::{
    event::{Event, WindowEvent},
    window::Window,
};

pub const MAX_ROWS: usize = 100_000;
const BUDGET_NS: u64 = 16_670_000;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Row {
    pub start_ns: u64,
    pub interval_ns: u64,
    pub update_count: u64,
    pub update_ns: u64,
    pub render_ns: u64,
    pub present_ns: u64,
    pub submitted: usize,
    pub post_clip: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Redraw {
    Warmup,
    Sample,
    Complete,
}

fn nanoseconds(duration: Duration) -> Result<u64, &'static str> {
    duration
        .as_nanos()
        .try_into()
        .map_err(|_| "timing duration overflow")
}

fn since(now: Instant, start: Instant) -> Result<Duration, &'static str> {
    now.checked_duration_since(start)
        .ok_or("monotonic clock went backwards")
}

struct Pending {
    row: Row,
    start: Instant,
    rendered: bool,
}

pub struct Capture {
    warmup: Duration,
    duration: Duration,
    limit: usize,
    first: Option<Instant>,
    previous: Option<Instant>,
    origin: Option<Instant>,
    pending: Option<Pending>,
    rows: Vec<Row>,
    surface: Option<SurfaceFingerprint>,
    stopped: bool,
}

impl Capture {
    pub fn new(warmup: Duration, duration: Duration, limit: usize) -> Result<Self, &'static str> {
        if limit == 0 || limit > MAX_ROWS || duration.is_zero() {
            return Err("invalid capture duration or row limit");
        }
        let mut rows = Vec::new();
        rows.try_reserve_exact(limit)
            .map_err(|_| "could not preallocate capture rows")?;
        Ok(Self {
            warmup,
            duration,
            limit,
            first: None,
            previous: None,
            origin: None,
            pending: None,
            rows,
            surface: None,
            stopped: false,
        })
    }

    pub fn redraw_on_surface(
        &mut self,
        start: Instant,
        actual: SurfaceFingerprint,
    ) -> Result<Redraw, &'static str> {
        match self.surface {
            Some(expected) if expected != actual => {
                self.stopped = true;
                return Err("display identity, size, scale, refresh or cursor capture changed");
            }
            // Wayland may report an output only after the first buffer is mapped.
            None if actual.has_output() => self.surface = Some(actual),
            _ => {}
        }
        self.redraw(start)
    }

    pub fn redraw(&mut self, start: Instant) -> Result<Redraw, &'static str> {
        if self.stopped {
            return Err("capture already stopped");
        }
        if let Some(previous) = self.previous.replace(start) {
            since(start, previous)?;
        }
        let first = *self.first.get_or_insert(start);
        if since(start, first)? < self.warmup {
            return Ok(Redraw::Warmup);
        }
        let origin = *self.origin.get_or_insert(start);
        let offset = since(start, origin)?;

        if let Some(previous) = &mut self.pending {
            if !previous.rendered {
                return Err("previous redraw did not finish");
            }
            previous.row.interval_ns = nanoseconds(since(start, previous.start)?)?;
        }
        if let Some(previous) = self.pending.take() {
            self.rows.push(previous.row);
        }
        if offset >= self.duration {
            self.stopped = true;
            return Ok(Redraw::Complete);
        }
        if self.rows.len() == self.limit {
            return Err("capture row limit exceeded");
        }
        self.pending = Some(Pending {
            row: Row {
                start_ns: nanoseconds(offset)?,
                ..Row::default()
            },
            start,
            rendered: false,
        });
        Ok(Redraw::Sample)
    }

    pub fn update(&mut self, elapsed: Duration) -> Result<(), &'static str> {
        if let Some(pending) = &mut self.pending {
            let row = &mut pending.row;
            row.update_ns = row
                .update_ns
                .checked_add(nanoseconds(elapsed)?)
                .ok_or("update duration sum overflow")?;
            row.update_count = row
                .update_count
                .checked_add(1)
                .ok_or("update count overflow")?;
        }
        Ok(())
    }

    pub fn update_replay(
        &mut self,
        app: &mut App,
        mut now: impl FnMut() -> Instant,
    ) -> Result<(), &'static str> {
        if self.stopped {
            return Err("capture already stopped");
        }
        let measured_start = self.pending.as_ref().map(|_| now());
        let origin = self.origin.or(self.first).ok_or("replay has not started")?;
        let start = self.previous.ok_or("missing replay redraw start")?;
        app.apply_replay_pose(replay::pose(since(start, origin)?));
        if let Some(measured_start) = measured_start {
            self.update(since(now(), measured_start)?)?;
        }
        Ok(())
    }

    pub fn frame(
        &mut self,
        render: Duration,
        present: Duration,
        submitted: usize,
        post_clip: usize,
    ) -> Result<(), &'static str> {
        let pending = self.pending.as_mut().ok_or("no sample is open")?;
        if pending.rendered {
            return Err("redraw already recorded");
        }
        pending.row.render_ns = nanoseconds(render)?;
        pending.row.present_ns = nanoseconds(present)?;
        pending.row.submitted = submitted;
        pending.row.post_clip = post_clip;
        pending.rendered = true;
        Ok(())
    }

    pub fn abort(&mut self) -> usize {
        self.stopped = true;
        let discarded = self.rows.len() + usize::from(self.pending.take().is_some());
        self.rows.clear();
        discarded
    }

    pub fn rows(&self) -> &[Row] {
        &self.rows
    }
}

#[derive(Debug, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean: f64,
    pub median: u64,
    pub p95: u64,
    pub p99: u64,
    pub max: u64,
    pub above: usize,
    pub fraction_above: f64,
}

pub fn summarize(values: impl Iterator<Item = u64>) -> Option<Summary> {
    let mut values: Vec<_> = values.collect();
    let count = values.len();
    if count == 0 {
        return None;
    }
    values.sort_unstable();
    let rank = |percent: usize| values[(percent * count).div_ceil(100) - 1];
    let sum: u128 = values.iter().map(|&value| u128::from(value)).sum();
    let above = count - values.partition_point(|&value| value <= BUDGET_NS);
    Some(Summary {
        count,
        mean: sum as f64 / count as f64,
        median: rank(50),
        p95: rank(95),
        p99: rank(99),
        max: values[count - 1],
        above,
        fraction_above: above as f64 / count as f64,
    })
}

pub struct Attempt {
    path: PathBuf,
    capture: Capture,
    metadata: Metadata,
    surface_recorded: bool,
    replay: bool,
    submitted: usize,
    terminal: bool,
}

impl Attempt {
    pub fn from_env() -> Result<Option<Self>, String> {
        let path = std::env::var_os("BELLA_TIMING_CAPTURE").map(PathBuf::from);
        let replay = replay::requested(
            std::env::var_os("BELLA_TIMING_REPLAY").as_deref(),
            path.is_some(),
        )?;
        let Some(path) = path else { return Ok(None) };
        let smoke = match std::env::var_os("BELLA_TIMING_SMOKE") {
            None => false,
            Some(value) if value == "1" => true,
            Some(_) => return Err("BELLA_TIMING_SMOKE must be unset or 1".into()),
        };
        Self::start(path, replay, smoke).map(Some)
    }

    pub(crate) fn start(path: PathBuf, replay: bool, smoke: bool) -> Result<Self, String> {
        let (mode, warmup, duration) = match (replay, smoke) {
            (true, true) => ("smoke-replay", 1, 2),
            (true, false) => ("protocol-replay", 10, 60),
            (false, true) => ("smoke-live", 1, 2),
            (false, false) => ("protocol-duration-live", 10, 60),
        };
        fs::create_dir(&path).map_err(|error| format!("create {}: {error}", path.display()))?;
        let mut attempt_log = File::create(path.join("attempt.txt"))
            .map_err(|error| format!("create attempt log in {}: {error}", path.display()))?;
        writeln!(attempt_log, "status=started\nmode={mode}")
            .map_err(|error| format!("write attempt log in {}: {error}", path.display()))?;
        let metadata = Metadata::new(mode, warmup, duration, replay, smoke);
        let capture = Capture::new(
            Duration::from_secs(warmup),
            Duration::from_secs(duration),
            MAX_ROWS,
        );
        match capture {
            Ok(capture) => Ok(Self {
                path,
                capture,
                metadata,
                surface_recorded: false,
                replay,
                submitted: 0,
                terminal: false,
            }),
            Err(error) => {
                metadata
                    .write(&path)
                    .map_err(|io| format!("{error}; metadata write failed: {io}"))?;
                writeln!(attempt_log, "status=aborted\nreason={error}")
                    .map_err(|io| format!("{error}; write attempt log failed: {io}"))?;
                Err(error.into())
            }
        }
    }

    pub fn replaying(&self) -> bool {
        self.replay
    }

    pub fn before_load(&mut self, demo: &DemoConfig, assets: Option<&Assets>) {
        self.metadata.before_load(demo, assets);
    }

    pub fn after_load(
        &mut self,
        demo: &DemoConfig,
        app: &App,
        extent: Extent,
    ) -> Result<(), String> {
        self.submitted = self.metadata.after_load(demo, app, extent, self.replay);
        self.metadata.validate()
    }

    pub fn active(&self) -> bool {
        self.capture.first.is_some()
    }

    pub fn sampling(&self) -> bool {
        self.capture.pending.is_some()
    }

    pub fn redraw(
        &mut self,
        window: &Window,
        display: &Presentation,
        physical: Size,
        backend: &str,
        capture_mode: CaptureMode,
    ) -> Result<Redraw, String> {
        let mut start = Instant::now();
        // winit supplies the monitor and its mode from event-loop state.
        // SurfaceState already tracks the physical window size from events.
        let monitor = window.current_monitor();
        let actual =
            SurfaceFingerprint::new(window, physical, monitor.as_ref(), backend, capture_mode);
        if !self.surface_recorded
            && let Some(first) = self.capture.first
            && since(start, first)? >= self.capture.warmup
        {
            self.metadata
                .surface(actual, monitor.as_ref(), display, backend);
            self.metadata.validate()?;
            self.surface_recorded = true;
            start = Instant::now();
        }
        Ok(self.capture.redraw_on_surface(start, actual)?)
    }

    pub fn update(&mut self, start: Instant, end: Instant) -> Result<(), &'static str> {
        self.capture.update(since(end, start)?)
    }

    pub fn update_replay(&mut self, app: &mut App) -> Result<(), &'static str> {
        self.capture.update_replay(app, Instant::now)
    }

    pub fn frame(
        &mut self,
        render_start: Instant,
        render_end: Instant,
        present: Option<Duration>,
        post_clip: usize,
    ) -> Result<(), &'static str> {
        self.capture.frame(
            since(render_end, render_start)?,
            present.ok_or("monotonic clock went backwards during presentation")?,
            self.submitted,
            post_clip,
        )
    }

    pub fn abort(mut self, reason: &str) {
        self.record_abort(reason);
    }

    fn record_abort(&mut self, reason: &str) {
        self.terminal = true;
        let discarded = self.capture.abort();
        let status = format!("status=aborted\nreason={reason:?}\ndiscarded_rows={discarded}");
        // Try the terminal log even if the metadata write fails.
        let metadata = self.metadata.write(&self.path);
        let log = self.log(&status);
        if let Err(error) = metadata.and(log) {
            eprintln!(
                "Timing capture output failed ({}): {error}",
                self.path.display()
            );
        }
        eprintln!("Timing capture aborted ({}): {reason}", self.path.display());
    }

    pub fn finish(mut self) -> bool {
        let emit = || -> io::Result<()> {
            self.metadata.write(&self.path)?;
            let rows = self.capture.rows();
            write_rows(&self.path.join("frames.csv"), rows)?;
            write_summary(&self.path.join("summary.csv"), rows)?;
            let total: u128 = rows.iter().map(|row| u128::from(row.interval_ns)).sum();
            self.log(&format!(
                "status=complete\nrows={}\ncaptured_interval_ns={total}\ncadence_hz={}",
                rows.len(),
                rows.len() as f64 * 1e9 / total as f64,
            ))
        };
        if let Err(error) = emit() {
            self.abort(&format!("write capture: {error}"));
            false
        } else {
            self.terminal = true;
            eprintln!("Timing capture saved in {}", self.path.display());
            true
        }
    }

    fn log(&self, status: &str) -> io::Result<()> {
        let mut log = OpenOptions::new()
            .append(true)
            .open(self.path.join("attempt.txt"))?;
        writeln!(log, "{status}")
    }
}

impl Drop for Attempt {
    fn drop(&mut self) {
        if !self.terminal {
            self.record_abort("native host ended before capture completed");
        }
    }
}

pub fn interruption(event: &Event<()>, change: &Change) -> Option<&'static str> {
    match event {
        Event::Suspended | Event::Resumed => Some("window lifecycle interrupted capture"),
        Event::WindowEvent { event, .. } => match event {
            WindowEvent::Focused(false) => Some("focus lost"),
            WindowEvent::Resized(_) if *change != Change::Keep => Some("window resized"),
            WindowEvent::ScaleFactorChanged { .. } => Some("window scale changed"),
            WindowEvent::Moved(_) => Some("window moved"),
            WindowEvent::Occluded(true) => Some("window occluded"),
            _ => None,
        },
        _ => None,
    }
    .or_else(|| (*change != Change::Keep).then_some("drawable surface changed"))
}

pub fn abort(attempt: &mut Option<Attempt>, reason: &str) {
    if let Some(attempt) = attempt.take() {
        attempt.abort(reason);
    }
}

fn write_rows(path: &std::path::Path, rows: &[Row]) -> io::Result<()> {
    let mut out = BufWriter::new(File::create(path)?);
    writeln!(
        out,
        "start_ns,interval_ns,update_count,update_ns,render_ns,present_call_ns,submitted_triangles,post_clip_triangles"
    )?;
    for row in rows {
        writeln!(
            out,
            "{},{},{},{},{},{},{},{}",
            row.start_ns,
            row.interval_ns,
            row.update_count,
            row.update_ns,
            row.render_ns,
            row.present_ns,
            row.submitted,
            row.post_clip,
        )?;
    }
    out.flush()
}

fn write_summary(path: &std::path::Path, rows: &[Row]) -> io::Result<()> {
    let mut out = BufWriter::new(File::create(path)?);
    writeln!(
        out,
        "series,count,mean_ns,median_ns,p95_ns,p99_ns,max_ns,count_above_16670000_ns,fraction_above_16670000_ns"
    )?;
    type Series = (&'static str, fn(&Row) -> u64);
    let series: [Series; 4] = [
        ("interval", |row| row.interval_ns),
        ("update_sum", |row| row.update_ns),
        ("render", |row| row.render_ns),
        ("present_call", |row| row.present_ns),
    ];
    for (name, read) in series {
        if let Some(s) = summarize(rows.iter().map(read)) {
            writeln!(
                out,
                "{name},{},{},{},{},{},{},{},{}",
                s.count, s.mean, s.median, s.p95, s.p99, s.max, s.above, s.fraction_above,
            )?;
        }
    }
    out.flush()
}
