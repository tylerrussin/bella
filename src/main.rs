mod math;
mod geometry;
mod loader;
mod renderer;
mod camera;
mod input;
mod app;
mod presentation;
mod recovery;
#[cfg(target_os = "linux")]
mod relative_motion;
mod timing;
mod replay;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use app::{App, CaptureMode, DemoConfig, HostAction};

use presentation::{Change, Presentation, SurfaceState};
use recovery::{Failure, Recovery, checked, native};
use timing::{Attempt, Redraw};

use winit::{
    event::{
        Event, StartCause, WindowEvent,
    },
    event_loop::{
        ControlFlow,
        EventLoop,
    },
    window::{
        CursorGrabMode,
        Window, WindowBuilder,
    },
};

#[derive(Default)]
struct FrameClock {
    previous: Option<Instant>,
}

impl FrameClock {
    fn reset(&mut self) {
        self.previous = None;
    }

    fn tick(&mut self, now: Instant) -> Duration {
        self.previous.replace(now)
            .map_or(Duration::ZERO, |previous| now.saturating_duration_since(previous))
    }
}

trait Cursor {
    fn drawable(&self) -> bool;
    fn check_motion(&self) -> Result<(), String>;
    fn grab(&self, mode: CursorGrabMode) -> Result<(), String>;
    fn visible(&self, visible: bool);
}

struct NativeCursor<'a> {
    window: &'a Window,
    drawable: bool,
    #[cfg(target_os = "linux")]
    inherited_socket: bool,
}

impl Cursor for NativeCursor<'_> {
    fn drawable(&self) -> bool {
        self.drawable
    }

    fn check_motion(&self) -> Result<(), String> {
        #[cfg(target_os = "linux")]
        {
            use winit::platform::wayland::WindowExtWayland;
            if self.window.wayland_display().is_some() {
                if self.inherited_socket {
                    return Err("cannot verify relative motion on an inherited Wayland socket".into());
                }
                return relative_motion::check_wayland_motion();
            }
            // winit's X11 backend emits MouseMotion from XI_RawMotion.
        }
        Ok(())
    }

    fn grab(&self, mode: CursorGrabMode) -> Result<(), String> {
        self.window.set_cursor_grab(mode).map_err(|error| error.to_string())
    }

    fn visible(&self, visible: bool) {
        self.window.set_cursor_visible(visible);
    }
}

fn capture(cursor: &impl Cursor) -> Result<CaptureMode, String> {
    cursor.check_motion()?;
    match cursor.grab(CursorGrabMode::Locked) {
        Ok(()) => Ok(CaptureMode::Locked),
        Err(locked) => cursor.grab(CursorGrabMode::Confined)
            .map(|()| CaptureMode::Confined)
            .map_err(|confined| format!("Locked failed ({locked}), Confined failed ({confined})")),
    }
}

fn release(cursor: &impl Cursor) -> Result<(), String> {
    let result = cursor.grab(CursorGrabMode::None);
    cursor.visible(true);
    if let Err(error) = &result {
        eprintln!("Cursor release failed: {error}. Check the window session and relaunch.");
    }
    result
}

fn apply_action(
    cursor: &impl Cursor,
    app: &mut App,
    clock: &mut FrameClock,
    action: HostAction,
) -> Option<ControlFlow> {
    match action {
        HostAction::None => {}
        HostAction::Capture if !app.capture_pending() => {}
        HostAction::Capture => {
            clock.reset();
            if !cursor.drawable() {
                app.capture_result(None);
                cursor.visible(true);
                return None;
            }
            match capture(cursor) {
                Ok(mode) => {
                    app.capture_result(Some(mode));
                    cursor.visible(false);
                }
                Err(error) => {
                    app.capture_result(None);
                    cursor.visible(true);
                    eprintln!("Navigation inactive: {error}. Left-click to retry or press Escape to exit.");
                }
            }
        }
        HostAction::Release => {
            clock.reset();
            if release(cursor).is_err() {
                return Some(ControlFlow::ExitWithCode(1));
            }
        }
        HostAction::Exit => {
            let _ = release(cursor);
            return Some(ControlFlow::Exit);
        }
    }
    None
}

fn abort_timed_navigation(
    cursor: &impl Cursor,
    app: &mut App,
    clock: &mut FrameClock,
    timing: &mut Option<Attempt>,
    reason: &str,
) -> Option<ControlFlow> {
    let attempt = timing.take()?;
    let replaying = attempt.replaying();
    attempt.abort(reason);
    if replaying {
        let action = app.end_replay();
        return apply_action(cursor, app, clock, action);
    }
    None
}

fn apply_timed_action(
    cursor: &impl Cursor,
    app: &mut App,
    clock: &mut FrameClock,
    timing: &mut Option<Attempt>,
    action: HostAction,
    interruption: Option<&str>,
) -> Option<ControlFlow> {
    if action == HostAction::Exit {
        timing::abort(timing, "exit requested");
        return apply_action(cursor, app, clock, action);
    }
    if let Some(reason) = interruption {
        if timing.as_ref().is_some_and(Attempt::replaying) {
            return abort_timed_navigation(cursor, app, clock, timing, reason);
        }
        timing::abort(timing, reason);
    }

    let capture_requested = action == HostAction::Capture;
    let flow = apply_action(cursor, app, clock, action);
    if capture_requested && app.capture_mode().is_none() {
        return abort_timed_navigation(cursor, app, clock, timing, "cursor capture failed");
    }
    if matches!(flow, Some(ControlFlow::ExitWithCode(_))) {
        timing::abort(timing, "native cursor operation failed");
    }
    flow
}

fn display_exit(cursor: &impl Cursor, app: &mut App, diagnostic: &str) -> ControlFlow {
    eprintln!("{diagnostic}");
    app.exit();
    let _ = release(cursor);
    ControlFlow::ExitWithCode(1)
}

fn main() {
    #[cfg(target_os = "linux")]
    relative_motion::run_probe_mode();

    let extent = renderer::Extent::default();
    let (width, height) = extent.dimensions();
    let mut timing = Attempt::from_env().unwrap_or_else(|error| {
        eprintln!("Timing capture setup failed: {error}");
        std::process::exit(1);
    });
    let replaying = timing.as_ref().is_some_and(Attempt::replaying);
    let demo = DemoConfig::reference(".");
    let assets = replaying.then(|| {
        replay::Assets::load(&demo).unwrap_or_else(|error| {
            timing::abort(&mut timing, &error);
            std::process::exit(1);
        })
    });
    if let Some(attempt) = &mut timing {
        attempt.before_load(&demo, assets.as_ref());
    }

    let app = match &assets {
        Some(assets) => App::new_replay(extent, &demo, assets),
        None => App::new(extent, &demo),
    };
    drop(assets);
    let mut app = match app {
        Ok(app) => app,
        Err(error) => {
            timing::abort(&mut timing, &format!("asset startup failed: {error}"));
            eprintln!("Startup failed: {error}");
            std::process::exit(1);
        }
    };

    if let Some(attempt) = &mut timing
        && let Err(error) = attempt.after_load(&demo, &app, extent)
    {
        timing::abort(&mut timing, &error);
        if replaying {
            std::process::exit(1);
        }
    }

    // winit may consume WAYLAND_SOCKET when it opens the display.
    #[cfg(target_os = "linux")]
    let inherited_socket = std::env::var_os("WAYLAND_SOCKET").is_some();
    let event_loop = native("Window event loop creation", EventLoop::new)
        .unwrap_or_else(|error| {
            let diagnostic = error.diagnostic(extent, None, "winit");
            timing::abort(&mut timing, &diagnostic);
            eprintln!("{diagnostic}");
            std::process::exit(1);
        });
    #[cfg(target_os = "linux")]
    let backend = {
        use winit::platform::wayland::EventLoopWindowTargetExtWayland;
        if event_loop.is_wayland() { "Wayland" } else { "X11" }
    };
    #[cfg(not(target_os = "linux"))]
    let backend = "winit";

    let builder = WindowBuilder::new()
        .with_title("3D Demo")
        .with_inner_size(
            winit::dpi::LogicalSize::new(
                width,
                height,
            )
        );
    let window = checked("Window creation", || builder.build(&event_loop))
        .unwrap_or_else(|error| {
            let diagnostic = error.diagnostic(extent, None, backend);
            timing::abort(&mut timing, &diagnostic);
            eprintln!("{diagnostic}");
            std::process::exit(1);
        });

    let mut surface = SurfaceState::default();
    let mut display: Option<Presentation> = None;
    let mut clock = FrameClock::default();
    let mut recovery = Recovery::default();
    event_loop.run(
        move |event, _, control_flow| {
            if matches!(*control_flow, ControlFlow::ExitWithCode(_)) {
                return;
            }
            let was_drawable = surface.drawable();
            let change = surface.event(&event, || window.inner_size(), || window.is_minimized());
            let mut interruption = timing.as_ref().filter(|attempt| attempt.active())
                .and_then(|_| timing::interruption(&event, &change));
            let cursor = NativeCursor {
                drawable: surface.drawable(),
                window: &window,
                #[cfg(target_os = "linux")]
                inherited_socket,
            };
            *control_flow = recovery.flow(surface.drawable(), Instant::now());
            // Let a focus loss or pause update App navigation before releasing.
            let releases_navigation = change == Change::Pause
                || matches!(&event, Event::WindowEvent { event: WindowEvent::Focused(false), .. });
            if !releases_navigation
                && let Some(reason) = interruption.take()
                && let Some(flow) = abort_timed_navigation(&cursor, &mut app, &mut clock, &mut timing, reason)
            {
                *control_flow = flow;
                return;
            }

            match change {
                Change::Keep => {}
                Change::Pause => {
                    let action = app.suspend_navigation();
                    if let Some(flow) = apply_timed_action(&cursor, &mut app, &mut clock, &mut timing, action, interruption.take()) {
                        *control_flow = flow;
                        return;
                    }
                }
                Change::Configure(size) => {
                    if !was_drawable {
                        clock.reset();
                    }
                    let result = match &mut display {
                        Some(current) => checked("Surface resize", || current.resize(size)),
                        None => checked("Pixels creation", || Presentation::new(&window, extent, size))
                            .map(|new| display = Some(new)),
                    };
                    if let Err(error) = result {
                        let diagnostic = error.diagnostic(extent, Some(size), backend);
                        timing::abort(&mut timing, &diagnostic);
                        *control_flow = display_exit(&cursor, &mut app, &diagnostic);
                        return;
                    }
                    if *control_flow == ControlFlow::Poll {
                        window.request_redraw();
                    }
                }
            }

            match event {
                Event::LoopDestroyed => timing::abort(&mut timing, "native event loop ended"),

                Event::NewEvents(StartCause::Init) if window.has_focus() => {
                    let action = app.handle_window_event(&WindowEvent::Focused(true));
                    if let Some(flow) = apply_timed_action(&cursor, &mut app, &mut clock, &mut timing, action, interruption.take()) {
                        *control_flow = flow;
                    }
                }

                Event::DeviceEvent {
                    event,
                    ..
                } => {
                    app.handle_device_event(&event);
                }

                Event::WindowEvent {
                    event,
                    ..
                } => {
                    let action = app.handle_window_event(&event);
                    if let Some(flow) = apply_timed_action(&cursor, &mut app, &mut clock, &mut timing, action, interruption.take()) {
                        *control_flow = flow;
                    }
                }

                Event::Suspended | Event::Resumed => clock.reset(),

                Event::MainEventsCleared if *control_flow == ControlFlow::Poll => {
                    if !app.replaying() {
                        let elapsed = clock.tick(Instant::now());
                        if let Some(attempt) = timing.as_mut().filter(|attempt| attempt.sampling()) {
                            let start = Instant::now();
                            app.update(elapsed);
                            if let Err(error) = attempt.update(start, Instant::now()) {
                                timing::abort(&mut timing, error);
                            }
                        } else {
                            app.update(elapsed);
                        }
                    }

                    window.request_redraw();
                }

                Event::RedrawRequested(_) if *control_flow == ControlFlow::Poll => {
                    let Some(display) = &mut display else { return };
                    let mut sample = false;
                    if let Some(attempt) = &mut timing {
                        match app.capture_mode().filter(|_| window.has_focus()) {
                            Some(mode) => {
                                let Some(physical) = surface.size() else { return };
                                let redraw = attempt.redraw(&window, display, physical, backend, mode)
                                    .and_then(|phase| {
                                        if app.replaying() && phase != Redraw::Complete {
                                            attempt.update_replay(&mut app)?;
                                        }
                                        Ok(phase)
                                    });
                                match redraw {
                                    Err(error) => {
                                        if let Some(flow) = abort_timed_navigation(
                                            &cursor, &mut app, &mut clock, &mut timing, &error,
                                        ) {
                                            *control_flow = flow;
                                            return;
                                        }
                                    }
                                    Ok(Redraw::Warmup) => {}
                                    Ok(Redraw::Sample) => sample = true,
                                    Ok(Redraw::Complete) => {
                                        if let Some(attempt) = timing.take() {
                                            let saved = attempt.finish();
                                            if app.replaying() {
                                                app.exit();
                                                let released = release(&cursor).is_ok();
                                                *control_flow = if saved && released {
                                                    ControlFlow::Exit
                                                } else {
                                                    ControlFlow::ExitWithCode(1)
                                                };
                                                return;
                                            }
                                        }
                                    }
                                }
                            }
                            None if attempt.active() => {
                                if let Some(flow) = abort_timed_navigation(
                                    &cursor, &mut app, &mut clock, &mut timing, "focus or cursor capture lost",
                                ) {
                                    *control_flow = flow;
                                    return;
                                }
                            }
                            None => {}
                        }
                    }

                    let frame = display.pixels.frame_mut();
                    let render_start = sample.then(Instant::now);
                    let rendered = if sample {
                        app.render_counted(frame)
                    } else {
                        app.render(frame).map(|()| 0)
                    };
                    let render_end = sample.then(Instant::now);
                    let post_clip = match rendered {
                        Ok(count) => count,
                        Err(error) => {
                            let failure = Failure { operation: "CPU frame rendering", cause: format!("{error:?}") };
                            let diagnostic = failure.diagnostic(extent, surface.size(), backend);
                            timing::abort(&mut timing, &diagnostic);
                            *control_flow = display_exit(&cursor, &mut app, &diagnostic);
                            return;
                        }
                    };

                    let mut present_elapsed = None;
                    let present = native("Presentation", || {
                        display.present(sample.then_some(&mut present_elapsed))
                    });
                    match (&present, timing.as_mut()) {
                        (Ok(Ok(())), Some(attempt)) => {
                            if let Some((start, end)) = render_start.zip(render_end)
                                && let Err(error) = attempt.frame(start, end, present_elapsed, post_clip)
                                && let Some(flow) = abort_timed_navigation(
                                    &cursor, &mut app, &mut clock, &mut timing, error,
                                )
                            {
                                *control_flow = flow;
                                return;
                            }
                        }
                        (Ok(Err(error)), Some(_)) => {
                            if let Some(flow) = abort_timed_navigation(
                                &cursor, &mut app, &mut clock, &mut timing, &format!("presentation failed: {error}"),
                            ) {
                                *control_flow = flow;
                                return;
                            }
                        }
                        (Err(error), Some(_)) => {
                            let diagnostic = error.diagnostic(extent, surface.size(), backend);
                            timing::abort(&mut timing, &diagnostic);
                        }
                        (_, None) => {}
                    }
                    let result = present.and_then(|result| {
                        recovery.finish(result, Instant::now(), || {
                            let size = surface.recovery_size(
                                window.inner_size(), window.is_minimized() == Some(true),
                            );
                            if let Some(size) = size {
                                checked("Surface reconfiguration", || display.resize(size))
                            } else {
                                app.suspend_navigation();
                                clock.reset();
                                release(&cursor).map_err(|cause| Failure {
                                    operation: "Cursor release",
                                    cause,
                                })
                            }
                        })
                    });
                    match result {
                        Err(error) => {
                            *control_flow = display_exit(&cursor, &mut app,
                                &error.diagnostic(extent, surface.size(), backend));
                        }
                        Ok(report) => {
                            if let Some(cause) = report {
                                eprintln!("Dropped frame ({backend}): {cause}. Waiting before retry.");
                            }
                            *control_flow = recovery.flow(surface.drawable(), Instant::now());
                        }
                    }
                }

                _ => {}
            }
        },
    );
}
