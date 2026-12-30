use crate::{
    app::{App, CaptureMode, DemoConfig},
    presentation::{Presentation, Size},
    renderer::Extent,
    replay::{self, Assets},
};
use std::{
    ffi::OsString,
    fs,
    io::{self, Write},
    path::Path,
    process::Command,
};
use winit::{monitor::MonitorHandle, window::Window};

const UNAVAILABLE: &str = "unavailable";

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct SurfaceFingerprint {
    pub monitor_id: Option<u32>,
    pub physical: Size,
    pub monitor_size: Option<Size>,
    pub monitor_refresh_millihertz: Option<u32>,
    pub window_scale: f64,
    pub monitor_scale: Option<f64>,
    pub capture_mode: CaptureMode,
}

impl SurfaceFingerprint {
    pub fn new(
        window: &Window,
        physical: Size,
        monitor: Option<&MonitorHandle>,
        backend: &str,
        capture_mode: CaptureMode,
    ) -> Self {
        Self {
            monitor_id: monitor.and_then(|monitor| monitor_id(monitor, backend)),
            physical,
            monitor_size: monitor
                .map(MonitorHandle::size)
                .filter(|size| size.width != 0 && size.height != 0),
            monitor_refresh_millihertz: monitor
                .and_then(MonitorHandle::refresh_rate_millihertz)
                .filter(|&rate| rate > 0),
            window_scale: window.scale_factor(),
            monitor_scale: monitor.map(MonitorHandle::scale_factor),
            capture_mode,
        }
    }

    pub fn has_output(&self) -> bool {
        self.monitor_id.is_some()
            && self.monitor_size.is_some()
            && self.monitor_refresh_millihertz.is_some()
            && self.monitor_scale.is_some()
    }
}

#[cfg(target_os = "linux")]
fn monitor_id(monitor: &MonitorHandle, backend: &str) -> Option<u32> {
    use winit::platform::{wayland::MonitorHandleExtWayland, x11::MonitorHandleExtX11};
    let id = match backend {
        "Wayland" => MonitorHandleExtWayland::native_id(monitor),
        "X11" => MonitorHandleExtX11::native_id(monitor),
        _ => return None,
    };
    (id != 0).then_some(id)
}

#[cfg(not(target_os = "linux"))]
fn monitor_id(_monitor: &MonitorHandle, _backend: &str) -> Option<u32> {
    None
}

const SELECTION_OVERRIDES: [&str; 4] = [
    "WGPU_BACKEND",
    "WGPU_ADAPTER_NAME",
    "WGPU_POWER_PREF",
    "WINIT_UNIX_BACKEND",
];

pub(crate) fn selection_overrides(
    mut read: impl FnMut(&'static str) -> Option<OsString>,
) -> [(&'static str, String); SELECTION_OVERRIDES.len()] {
    SELECTION_OVERRIDES.map(|key| {
        let value = match read(key) {
            None => "unset".to_owned(),
            Some(value) => value
                .into_string()
                .unwrap_or_else(|_| "unavailable (non-Unicode value)".to_owned()),
        };
        (key, value)
    })
}

pub struct Metadata {
    fields: Vec<(&'static str, String)>,
    missing: Vec<&'static str>,
    invalid: Vec<&'static str>,
    asset_hashes: [Option<String>; 2],
}

fn command(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8(output.stdout).ok()?;
    Some(text.trim_end_matches(['\r', '\n']).to_owned())
}

fn sha256(path: &Path) -> Option<String> {
    let value = command("sha256sum", &["--", path.to_str()?])?;
    let hash = value.split_whitespace().next()?;
    (hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())).then(|| hash.to_owned())
}

fn executable_hash() -> Option<String> {
    // sha256sum is a child process. Name this process's executable through
    // procfs so an on-disk replacement cannot change the bytes we hash.
    #[cfg(target_os = "linux")]
    let path = std::path::PathBuf::from(format!("/proc/{}/exe", std::process::id()));
    #[cfg(not(target_os = "linux"))]
    let path = std::env::current_exe().ok()?;
    sha256(&path)
}

impl Metadata {
    pub fn new(mode: &str, warmup: u64, duration: u64, replay: bool, smoke: bool) -> Self {
        let mut metadata = Self {
            fields: Vec::new(),
            missing: Vec::new(),
            invalid: Vec::new(),
            asset_hashes: [None, None],
        };
        metadata.set("schema", "bella-frame-timing-v1");
        metadata.set("mode", mode);
        metadata.set("route", if replay { replay::ID } else { "live" });
        if replay {
            metadata.set("route_artifact", replay::ARTIFACT);
            metadata.set("route_period_ns", replay::PERIOD.as_nanos());
            metadata.set("route_eye_y", replay::EYE_Y);
            metadata.set(
                "route_interpolation",
                "linear; seconds and [X, Z, yaw, pitch]",
            );
            metadata.set("route_keys", format_args!("{:?}", replay::KEYS));
        }
        metadata.set("warmup_seconds", warmup);
        metadata.set("capture_seconds", duration);
        metadata.set(
            "comparison_status",
            match (replay, smoke) {
                (true, true) => "smoke only",
                (true, false) => "protocol replay; requires CE-021 target verification",
                (false, _) => "instrumentation only; reference-v1 replay required",
            },
        );
        metadata.set("package_version", env!("CARGO_PKG_VERSION"));
        for (key, value) in [
            ("compile_inputs_sha256", env!("BELLA_BUILD_INPUTS_SHA256")),
            ("compile_rustc_vv_escaped", env!("BELLA_BUILD_RUSTC")),
            ("compile_cargo", env!("BELLA_BUILD_CARGO")),
            ("compile_profile", env!("BELLA_BUILD_PROFILE")),
            ("compile_opt_level", env!("BELLA_BUILD_OPT_LEVEL")),
            ("compile_debug", env!("BELLA_BUILD_DEBUG")),
            ("compile_target", env!("BELLA_BUILD_TARGET")),
            (
                "compile_rustflags_escaped",
                env!("BELLA_BUILD_CARGO_ENCODED_RUSTFLAGS"),
            ),
        ] {
            metadata.required(key, (value != UNAVAILABLE).then(|| value.to_owned()));
        }
        if env!("BELLA_BUILD_PROFILE") != "release" {
            metadata.invalid.push("release profile required");
        }
        metadata.required("executable_sha256", executable_hash());
        metadata.required("checkout_git_head", command("git", &["rev-parse", "HEAD"]));
        metadata.required(
            "checkout_git_status_porcelain",
            command("git", &["status", "--porcelain"]),
        );
        metadata.required(
            "checkout_cargo_lock_sha256",
            sha256(Path::new("Cargo.lock")),
        );
        metadata.required("host_cargo_version", command("cargo", &["-V"]));
        metadata.required("kernel", command("uname", &["-srvm"]));
        metadata.required("os_release", fs::read_to_string("/etc/os-release").ok());
        metadata.required(
            "session_xdg_session_type",
            std::env::var("XDG_SESSION_TYPE")
                .ok()
                .filter(|x| !x.is_empty()),
        );
        metadata.optional(
            "desktop_xdg_current_desktop",
            std::env::var("XDG_CURRENT_DESKTOP").ok(),
        );
        metadata.optional(
            "cpu_model",
            fs::read_to_string("/proc/cpuinfo").ok().and_then(|info| {
                info.lines().find_map(|line| {
                    let (key, value) = line.split_once(':')?;
                    (key.trim() == "model name").then(|| value.trim().to_owned())
                })
            }),
        );
        for (key, value) in selection_overrides(std::env::var_os) {
            metadata.set(key, value);
        }
        metadata
    }

    pub fn before_load(&mut self, demo: &DemoConfig, assets: Option<&Assets>) {
        self.set("mesh_path", demo.mesh_path.display());
        self.set("texture_path", demo.texture_path.display());
        self.set("vertical_fov_deg", demo.vertical_fov_deg);
        self.set("near", demo.near);
        self.set("far", demo.far);
        self.asset_hashes = if let Some(assets) = assets {
            let world: [[f32; 4]; 4] = std::array::from_fn(|row| {
                std::array::from_fn(|column| demo.world.get(row, column))
            });
            self.set("world_matrix_row_major", format_args!("{world:?}"));
            self.set(
                "asset_verification",
                "decoded from SHA-256 verified byte snapshots",
            );
            assets.hashes().map(|hash| Some(hash.to_owned()))
        } else {
            [sha256(&demo.mesh_path), sha256(&demo.texture_path)]
        };
        self.required("mesh_sha256", self.asset_hashes[0].clone());
        self.required("texture_sha256", self.asset_hashes[1].clone());
    }

    pub fn after_load(
        &mut self,
        demo: &DemoConfig,
        app: &App,
        extent: Extent,
        replay: bool,
    ) -> usize {
        if !replay {
            let after = [sha256(&demo.mesh_path), sha256(&demo.texture_path)];
            if self.asset_hashes != after || after.contains(&None) {
                self.invalid
                    .push("asset hashes unavailable or changed across startup");
            }
        }
        let (internal_width, internal_height) = extent.dimensions();
        let (submitted, (texture_width, texture_height), texture_bytes) = app.asset_metrics();
        self.set("internal_width", internal_width);
        self.set("internal_height", internal_height);
        self.set("submitted_triangles", submitted);
        for (axis, (min, max)) in ["mesh_x_bounds", "mesh_y_bounds", "mesh_z_bounds"]
            .into_iter()
            .zip(app.source_mesh_bounds())
        {
            self.set(axis, format_args!("{min},{max}"));
        }
        self.set("texture_width", texture_width);
        self.set("texture_height", texture_height);
        self.set("decoded_rgba8_bytes", texture_bytes);
        submitted
    }

    pub fn surface(
        &mut self,
        surface: SurfaceFingerprint,
        monitor: Option<&MonitorHandle>,
        display: &Presentation,
        backend: &str,
    ) {
        let adapter = display.pixels.adapter().get_info();
        self.required(
            "winit_backend",
            (backend != "winit").then(|| backend.to_owned()),
        );
        self.set("wgpu_backend", format_args!("{:?}", adapter.backend));
        let reported_name = adapter.name.to_ascii_lowercase();
        let software = adapter.device_type == pixels::wgpu::DeviceType::Cpu
            || ["llvmpipe", "softpipe", "lavapipe", "swiftshader"]
                .iter()
                .any(|name| reported_name.contains(name));
        self.required("adapter_name", nonempty(adapter.name));
        self.set("adapter_vendor_id", format_args!("{:#06x}", adapter.vendor));
        self.set("adapter_device_id", format_args!("{:#06x}", adapter.device));
        self.set(
            "adapter_device_type",
            format_args!("{:?}", adapter.device_type),
        );
        self.required("adapter_driver", nonempty(adapter.driver));
        self.required("adapter_driver_info", nonempty(adapter.driver_info));
        if software {
            self.invalid.push("wgpu selected a software adapter");
        }
        self.set("physical_width", surface.physical.width);
        self.set("physical_height", surface.physical.height);
        self.set("window_scale_factor", surface.window_scale);
        self.set("capture_mode", format_args!("{:?}", surface.capture_mode));
        self.required(
            "monitor_native_id",
            surface.monitor_id.map(|id| id.to_string()),
        );
        self.required(
            "monitor_name",
            monitor.and_then(MonitorHandle::name).and_then(nonempty),
        );
        self.required(
            "monitor_size",
            surface
                .monitor_size
                .map(|size| format!("{}x{}", size.width, size.height)),
        );
        self.required(
            "monitor_refresh_millihertz",
            surface
                .monitor_refresh_millihertz
                .map(|rate| rate.to_string()),
        );
        self.required(
            "monitor_scale_factor",
            surface.monitor_scale.map(|scale| scale.to_string()),
        );
        self.set("presentation_requested_mode", "AutoVsync");
        self.set("presentation_effective_mode", "unknown");
        self.set("presentation_scaling", "nearest fit, black bars");
        self.set(
            "present_call_measurement",
            "CPU wall time inside pixels::render_with",
        );
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.missing.is_empty() && self.invalid.is_empty() {
            return Ok(());
        }
        let mut reasons = self.invalid.join("; ");
        if !self.missing.is_empty() {
            if !reasons.is_empty() {
                reasons.push_str("; ");
            }
            reasons.push_str("required metadata unavailable: ");
            reasons.push_str(&self.missing.join(", "));
        }
        Err(reasons)
    }

    pub fn write(&self, directory: &Path) -> io::Result<()> {
        let mut file = io::BufWriter::new(fs::File::create(directory.join("metadata.txt"))?);
        for (key, value) in &self.fields {
            writeln!(file, "{key}={value:?}")?;
        }
        file.flush()
    }

    fn set(&mut self, key: &'static str, value: impl ToString) {
        self.fields.push((key, value.to_string()));
    }

    fn optional(&mut self, key: &'static str, value: Option<String>) {
        self.set(key, value.unwrap_or_else(|| UNAVAILABLE.to_owned()));
    }

    fn required(&mut self, key: &'static str, value: Option<String>) {
        if value.is_none() {
            self.missing.push(key);
        }
        self.optional(key, value);
    }
}

fn nonempty(value: String) -> Option<String> {
    (!value.trim().is_empty()).then_some(value)
}
