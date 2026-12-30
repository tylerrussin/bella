use crate::presentation::Size;
use crate::renderer::Extent;
use pixels::wgpu::SurfaceError;
use std::error::Error;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::time::{Duration, Instant};
use winit::event_loop::ControlFlow;

#[derive(Debug)]
pub struct Failure {
    pub operation: &'static str,
    pub cause: String,
}

impl Failure {
    fn from_error(operation: &'static str, error: &dyn Error) -> Self {
        let mut cause = error.to_string();
        let mut source = error.source();
        while let Some(next) = source {
            cause.push_str(&format!(": {next}"));
            source = next.source();
        }
        Self { operation, cause }
    }

    pub fn diagnostic(&self, extent: Extent, size: Option<Size>, backend: &str) -> String {
        let (w, h) = extent.dimensions();
        let physical = size.map_or_else(
            || "unavailable".into(),
            |s| format!("{}x{}", s.width, s.height),
        );
        format!(
            "{} failed (backend {backend}, physical {physical}, internal {w}x{h}): {}. Check the display session, graphics driver and backend settings, then relaunch.",
            self.operation, self.cause
        )
    }
}

// winit 0.28 has no fallible Linux EventLoop constructor. wgpu 0.16 can
// panic when configuring, acquiring or presenting a surface, or when
// WGPU_ADAPTER_NAME selects no adapter during pixels creation.
// Only these known fatal paths are translated. Never reuse a panicked device.
pub fn native<T>(operation: &'static str, call: impl FnOnce() -> T) -> Result<T, Failure> {
    catch_unwind(AssertUnwindSafe(call)).map_err(|payload| {
        let text = payload
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| payload.downcast_ref::<&str>().copied())
            .unwrap_or("");
        let missing_adapter = operation == "Pixels creation"
            && text == "WGPU_ADAPTER_NAME set but no matching adapter found!";
        // wgpu labels even these device failures "Validation Error". Keep
        // unrelated validation failures on the normal panic path.
        let surface_cause = text
            .strip_prefix("Error in Surface::get_current_texture_view:")
            .or_else(|| text.strip_prefix("Error in Surface::present:"))
            .and_then(|details| details.lines().last())
            .map(str::trim);
        let device_failure = matches!(
            surface_cause,
            Some("Not enough memory left" | "Parent device is lost")
        );
        if missing_adapter
            || device_failure
            || [
                "Failed to initialize any backend!",
                "Failed to initialize X11 backend",
                "Failed to initialize Wayland backend",
                "Unknown environment variable value for WINIT_UNIX_BACKEND",
                "Error in Surface::configure:",
            ]
            .iter()
            .any(|prefix| text.starts_with(prefix))
        {
            Failure {
                operation,
                cause: text.to_owned(),
            }
        } else {
            resume_unwind(payload)
        }
    })
}

pub fn checked<T, E: Error>(
    operation: &'static str,
    call: impl FnOnce() -> Result<T, E>,
) -> Result<T, Failure> {
    native(operation, call)?.map_err(|error| Failure::from_error(operation, &error))
}

#[derive(Default)]
pub struct Recovery {
    consecutive: u8,
    retry_at: Option<Instant>,
    last_report: Option<Instant>,
}

impl Recovery {
    pub fn flow(&self, drawable: bool, now: Instant) -> ControlFlow {
        if !drawable {
            return ControlFlow::Wait;
        }
        match self.retry_at {
            Some(deadline) if now < deadline => ControlFlow::WaitUntil(deadline),
            _ => ControlFlow::Poll,
        }
    }

    // Count one returned result per redraw, regardless of pixels' internal acquisition retry.
    pub fn finish(
        &mut self,
        result: Result<(), pixels::Error>,
        now: Instant,
        reconfigure: impl FnOnce() -> Result<(), Failure>,
    ) -> Result<Option<String>, Failure> {
        let Err(error) = result else {
            self.consecutive = 0;
            self.retry_at = None;
            return Ok(None);
        };
        let resize = match &error {
            pixels::Error::Surface(SurfaceError::Timeout) => false,
            pixels::Error::Surface(SurfaceError::Lost | SurfaceError::Outdated) => true,
            _ => return Err(Failure::from_error("Presentation", &error)),
        };
        self.consecutive += 1;
        if self.consecutive >= 3 {
            return Err(Failure::from_error(
                "Presentation after three consecutive attempts",
                &error,
            ));
        }
        self.retry_at = Some(now + Duration::from_millis(16));
        if resize {
            reconfigure().map_err(|mut failure| {
                let original = Failure::from_error("Presentation", &error);
                failure.cause = format!("{} (after {})", failure.cause, original.cause);
                failure
            })?;
        }
        if self
            .last_report
            .is_none_or(|last| now.saturating_duration_since(last) >= Duration::from_secs(1))
        {
            self.last_report = Some(now);
            Ok(Some(Failure::from_error("Presentation", &error).cause))
        } else {
            Ok(None)
        }
    }
}
