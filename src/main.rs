mod math;
mod geometry;
mod loader;
mod renderer;
mod camera;
mod input;
mod app;
mod presentation;
mod recovery;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use app::{App, CaptureMode, DemoConfig, HostAction};

use presentation::{Change, Presentation, SurfaceState};
use recovery::{Failure, Recovery, checked, native};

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
                return check_wayland_motion();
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

#[cfg(target_os = "linux")]
fn check_wayland_motion() -> Result<(), String> {
    use wayland_client::{Display, GlobalManager};

    // winit exposes only a raw display pointer. Use a separate safe registry query.
    let display = Display::connect_to_env()
        .map_err(|error| format!("relative motion probe could not connect to Wayland: {error}"))?;
    let mut queue = display.create_event_queue();
    let attached = (*display).clone().attach(queue.token());
    let globals = GlobalManager::new(&attached);
    queue.sync_roundtrip(&mut (), |_, _, _| {})
        .map_err(|error| format!("Wayland relative motion probe failed: {error}"))?;
    require_relative_pointer(&globals.list())
}

#[cfg(target_os = "linux")]
fn require_relative_pointer(globals: &[(u32, String, u32)]) -> Result<(), String> {
    if globals.iter().any(|(_, name, version)| {
        name == "zwp_relative_pointer_manager_v1" && *version >= 1
    }) {
        Ok(())
    } else {
        Err("Wayland compositor lacks relative motion (zwp_relative_pointer_manager_v1)".into())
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

fn display_exit(cursor: &impl Cursor, app: &mut App, diagnostic: &str) -> ControlFlow {
    eprintln!("{diagnostic}");
    app.exit();
    let _ = release(cursor);
    ControlFlow::ExitWithCode(1)
}

fn main() {
    let extent = renderer::Extent::default();
    let (width, height) = extent.dimensions();

    let mut app = match App::new(extent, &DemoConfig::reference(".")) {
        Ok(app) => app,
        Err(error) => {
            eprintln!("Startup failed: {error}");
            std::process::exit(1);
        }
    };

    // winit may consume WAYLAND_SOCKET when it opens the display.
    #[cfg(target_os = "linux")]
    let inherited_socket = std::env::var_os("WAYLAND_SOCKET").is_some();
    let event_loop = native("Window event loop creation", EventLoop::new)
        .unwrap_or_else(|error| {
            eprintln!("{}", error.diagnostic(extent, None, "winit"));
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
            eprintln!("{}", error.diagnostic(extent, None, backend));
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
            let cursor = NativeCursor {
                drawable: surface.drawable(),
                window: &window,
                #[cfg(target_os = "linux")]
                inherited_socket,
            };
            *control_flow = recovery.flow(surface.drawable(), Instant::now());

            match change {
                Change::Keep => {}
                Change::Pause => {
                    let action = app.suspend_navigation();
                    if let Some(flow) = apply_action(&cursor, &mut app, &mut clock, action) {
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
                        *control_flow = display_exit(&cursor, &mut app,
                            &error.diagnostic(extent, Some(size), backend));
                        return;
                    }
                    if *control_flow == ControlFlow::Poll {
                        window.request_redraw();
                    }
                }
            }

            match event {
                Event::NewEvents(StartCause::Init) if window.has_focus() => {
                    let action = app.handle_window_event(&WindowEvent::Focused(true));
                    if let Some(flow) = apply_action(&cursor, &mut app, &mut clock, action) {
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
                    if let Some(flow) = apply_action(&cursor, &mut app, &mut clock, action) {
                        *control_flow = flow;
                    }
                }

                Event::Suspended | Event::Resumed => clock.reset(),

                Event::MainEventsCleared if *control_flow == ControlFlow::Poll => {
                    app.update(clock.tick(Instant::now()));

                    window.request_redraw();
                }

                Event::RedrawRequested(_) if *control_flow == ControlFlow::Poll => {
                    let Some(display) = &mut display else { return };
                    let frame = display.pixels.frame_mut();

                    if let Err(error) = app.render(frame) {
                        let failure = Failure { operation: "CPU frame rendering", cause: format!("{error:?}") };
                        *control_flow = display_exit(&cursor, &mut app,
                            &failure.diagnostic(extent, surface.size(), backend));
                        return;
                    }

                    let result = native("Presentation", || display.present()).and_then(|result| {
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
