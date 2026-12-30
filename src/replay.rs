//! The CE-018 reference-v1 route and its exact reference input bundle.

use std::{
    ffi::OsStr,
    fs::{self, File},
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
    time::Duration,
};

use crate::{app::DemoConfig, math::vec3::Vec3};

pub const ID: &str = "reference-v1";
pub const ARTIFACT: &str = "src/replay.rs";
pub const EYE_Y: f32 = 1.7;
pub const PERIOD: Duration = Duration::from_secs(20);

// Seconds and [X, Z, yaw, pitch]. Angles use radians.
pub const KEYS: [(f64, [f32; 4]); 5] = [
    (0.0, [0.0, 0.0, 0.0, 0.0]),
    (5.0, [0.0, 5.0, 0.0, -0.35]),
    (10.0, [3.0, 5.0, 0.65, -0.2]),
    (15.0, [-3.0, 5.0, -0.65, -0.2]),
    (20.0, [0.0, 0.0, 0.0, 0.0]),
];

pub fn requested(value: Option<&OsStr>, capture: bool) -> Result<bool, &'static str> {
    match value {
        None => Ok(false),
        Some(value) if value != ID => Err("BELLA_TIMING_REPLAY must be unset or reference-v1"),
        Some(_) if !capture => Err("BELLA_TIMING_REPLAY requires BELLA_TIMING_CAPTURE"),
        Some(_) => Ok(true),
    }
}

pub struct Pose {
    pub position: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

pub fn pose(elapsed: Duration) -> Pose {
    let wrapped_ns = elapsed.as_nanos() % PERIOD.as_nanos();
    let seconds = wrapped_ns as f64 / 1e9;
    // The keys cover the entire half-open period.
    let right = KEYS.partition_point(|(time, _)| *time <= seconds);
    let (t0, from) = KEYS[right - 1];
    let (t1, to) = KEYS[right];
    let fraction = (seconds - t0) / (t1 - t0);
    let [x, z, yaw, pitch] = std::array::from_fn(|i| {
        let from = f64::from(from[i]);
        let to = f64::from(to[i]);
        (from + (to - from) * fraction) as f32
    });
    Pose {
        position: Vec3::point(x, EYE_Y, z),
        yaw,
        pitch,
    }
}

const MESH_SHA256: &str = "50d1844f91e05a005e6a4c6b46e318b04afa6b9a9dc86a028c42757671e022c1";
const TEXTURE_SHA256: &str = "d71ee36f4576299c4d263923af9dd164f29b12155be2d4928e3bf5a881619c37";

/// Read once, verify the exact encoded bytes, and decode only those snapshots.
pub struct Assets {
    mesh: Vec<u8>,
    texture: Vec<u8>,
}

impl Assets {
    pub fn load(demo: &DemoConfig) -> Result<Self, String> {
        Ok(Self {
            mesh: read_asset(&demo.mesh_path, 809, MESH_SHA256)?,
            texture: read_asset(&demo.texture_path, 135, TEXTURE_SHA256)?,
        })
    }

    pub fn mesh(&self) -> &[u8] {
        &self.mesh
    }

    pub fn texture(&self) -> &[u8] {
        &self.texture
    }

    pub fn hashes(&self) -> [&'static str; 2] {
        [MESH_SHA256, TEXTURE_SHA256]
    }
}

fn read_asset(path: &Path, length: usize, expected: &str) -> Result<Vec<u8>, String> {
    let contextual = |error| format!("reference-v1 asset {}: {error}", path.display());
    let regular_required = || {
        format!(
            "reference-v1 asset {} must be a regular file",
            path.display()
        )
    };
    // Inspect the path before opening it, since opening a FIFO can block.
    if !fs::metadata(path).map_err(contextual)?.is_file() {
        return Err(regular_required());
    }
    let file = File::open(path).map_err(contextual)?;
    if !file.metadata().map_err(contextual)?.is_file() {
        return Err(regular_required());
    }
    let mut bytes = Vec::with_capacity(length + 1);
    file.take((length + 1) as u64)
        .read_to_end(&mut bytes)
        .map_err(contextual)?;
    if bytes.len() != length {
        return Err(format!(
            "reference-v1 asset {} has an unexpected length; expected {length} bytes",
            path.display()
        ));
    }

    let error = |cause| format!("hash reference-v1 asset {}: {cause}", path.display());
    let mut child = Command::new("sha256sum")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|cause| error(cause.to_string()))?;
    let written = child.stdin.take().expect("piped stdin").write_all(&bytes);
    // Reap the child even if writing input fails.
    let output = child
        .wait_with_output()
        .map_err(|cause| error(cause.to_string()))?;
    written.map_err(|cause| error(cause.to_string()))?;
    if !output.status.success() {
        return Err(error(output.status.to_string()));
    }
    let reported = String::from_utf8_lossy(&output.stdout);
    let actual = reported.split_whitespace().next().unwrap_or("unavailable");
    if actual != expected {
        return Err(format!(
            "reference-v1 asset {} SHA-256 mismatch; expected {expected}, got {actual}",
            path.display()
        ));
    }
    Ok(bytes)
}
