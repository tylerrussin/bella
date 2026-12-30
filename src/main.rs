mod math;
mod geometry;
mod loader;
mod renderer;
mod camera;
mod input;
mod app;

#[cfg(test)]
mod tests;

use std::time::{Duration, Instant};

use app::{App, DemoConfig, HostAction};

use pixels::{Pixels, SurfaceTexture};

use winit::{
    event::{
        Event, WindowEvent,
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

fn dispatch(
    window: &Window,
    app: &mut App,
    clock: &mut FrameClock,
    event: &WindowEvent,
) -> Option<ControlFlow> {
    match app.handle_window_event(event) {
        HostAction::None => {}
        HostAction::Capture => {
            clock.reset();
            let size = window.inner_size();
            let captured = size.width > 0 && size.height > 0 && window
                .set_cursor_grab(CursorGrabMode::Locked)
                .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
                .is_ok();
            window.set_cursor_visible(!captured);
            app.capture_result(captured);
        }
        HostAction::Release => {
            clock.reset();
            window.set_cursor_visible(true);
            if let Err(error) = window.set_cursor_grab(CursorGrabMode::None) {
                eprintln!("Cursor release failed: {error}");
                return Some(ControlFlow::ExitWithCode(1));
            }
        }
        HostAction::Exit => return Some(ControlFlow::Exit),
    }
    None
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

    let event_loop = EventLoop::new();

    let window = WindowBuilder::new()
        .with_title("3D Demo")
        .with_inner_size(
            winit::dpi::LogicalSize::new(
                width,
                height,
            )
        )
        .build(&event_loop)
        .unwrap();

    let surface_texture =
        SurfaceTexture::new(width, height, &window);

    let mut pixels =
        Pixels::new(
            width,
            height,
            surface_texture,
        )
        .unwrap();

    let mut clock = FrameClock::default();
    if window.has_focus() {
        dispatch(&window, &mut app, &mut clock, &WindowEvent::Focused(true));
    }
    event_loop.run(
        move |event, _, control_flow| {
            *control_flow = ControlFlow::Poll;

            match event {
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
                    if let Some(flow) = dispatch(&window, &mut app, &mut clock, &event) {
                        *control_flow = flow;
                    }
                }

                Event::Suspended | Event::Resumed => clock.reset(),

                Event::MainEventsCleared => {
                    app.update(clock.tick(Instant::now()));

                    window.request_redraw();
                }

                Event::RedrawRequested(_) => {
                    let frame =
                        pixels.frame_mut();

                    if let Err(error) = app.render(frame) {
                        eprintln!("Invalid render storage for {width}x{height}: {error:?}");
                        *control_flow = ControlFlow::ExitWithCode(1);
                        return;
                    }

                    pixels.render().unwrap();
                }

                _ => {}
            }
        },
    );
}
