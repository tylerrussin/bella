use crate::renderer::Extent;
use pixels::{Pixels, SurfaceTexture, wgpu};
use std::time::{Duration, Instant};
use winit::{
    dpi::PhysicalSize,
    event::{Event, StartCause, WindowEvent},
    window::Window,
};

pub type Size = PhysicalSize<u32>;

#[derive(Debug, PartialEq)]
pub enum Change {
    Keep,
    Pause,
    Configure(Size),
}

#[derive(Default)]
pub struct SurfaceState {
    suspended: bool,
    minimized: bool,
    drawable: Option<Size>,
    initialized: bool,
}

impl SurfaceState {
    pub fn drawable(&self) -> bool {
        self.drawable.is_some()
    }

    pub fn event(
        &mut self,
        event: &Event<()>,
        inner_size: impl FnOnce() -> Size,
        minimized: impl FnOnce() -> Option<bool>,
    ) -> Change {
        match event {
            Event::NewEvents(StartCause::Init) => {
                self.observe(inner_size(), minimized() == Some(true))
            }
            Event::Suspended => {
                self.suspended = true;
                self.observe(Size::new(0, 0), self.minimized)
            }
            Event::Resumed => {
                self.suspended = false;
                self.observe(inner_size(), minimized() == Some(true))
            }
            Event::WindowEvent { event, .. } => self.window_event(event, minimized),
            Event::MainEventsCleared => match minimized() {
                Some(minimized) if minimized != self.minimized => {
                    self.observe(inner_size(), minimized)
                }
                _ => Change::Keep,
            },
            _ => Change::Keep,
        }
    }

    pub fn window_event(
        &mut self,
        event: &WindowEvent,
        minimized: impl FnOnce() -> Option<bool>,
    ) -> Change {
        let size = match event {
            WindowEvent::Resized(size) => *size,
            WindowEvent::ScaleFactorChanged { new_inner_size, .. } => **new_inner_size,
            _ => return Change::Keep,
        };
        self.observe(size, minimized() == Some(true))
    }

    pub fn size(&self) -> Option<Size> {
        self.drawable
    }

    pub fn recovery_size(&mut self, size: Size, minimized: bool) -> Option<Size> {
        self.observe(size, minimized);
        self.drawable
    }

    fn observe(&mut self, size: Size, minimized: bool) -> Change {
        self.minimized = minimized;
        let next =
            (!self.suspended && !minimized && size.width > 0 && size.height > 0).then_some(size);
        if self.initialized && self.drawable == next {
            return Change::Keep;
        }
        self.initialized = true;
        self.drawable = next;
        next.map_or(Change::Pause, Change::Configure)
    }
}

// Round the non-limiting axis to the nearest physical pixel. Odd leftover
// pixels go in the right or bottom bar. The caller supplies a nonzero size.
pub fn fit(extent: Extent, size: Size) -> [u32; 4] {
    let (w, h) = extent.dimensions();
    let scale = (size.width as f64 / w as f64).min(size.height as f64 / h as f64);
    let width = ((w as f64 * scale).round() as u32).clamp(1, size.width);
    let height = ((h as f64 * scale).round() as u32).clamp(1, size.height);
    [
        (size.width - width) / 2,
        (size.height - height) / 2,
        width,
        height,
    ]
}

pub fn frame_position(extent: Extent, viewport: [u32; 4], x: f64, y: f64) -> Option<(i32, i32)> {
    let [left, top, w, h] = viewport;
    if !x.is_finite()
        || !y.is_finite()
        || w == 0
        || h == 0
        || x < left as f64
        || y < top as f64
        || x >= (left + w) as f64
        || y >= (top + h) as f64
    {
        return None;
    }
    let (fw, fh) = extent.dimensions();
    Some((
        ((x - left as f64) * fw as f64 / w as f64).floor() as i32,
        ((y - top as f64) * fh as f64 / h as f64).floor() as i32,
    ))
}

pub struct Presentation {
    pub pixels: Pixels,
    pipeline: wgpu::RenderPipeline,
    bindings: wgpu::BindGroup,
    viewport: [u32; 4],
    extent: Extent,
}

impl Presentation {
    pub fn new(window: &Window, extent: Extent, size: Size) -> Result<Self, pixels::Error> {
        let surface = SurfaceTexture::new(size.width, size.height, window);
        let (width, height) = extent.dimensions();
        let pixels = Pixels::new(width, height, surface)?;
        let device = pixels.device();
        let shader = device.create_shader_module(wgpu::include_wgsl!("present.wgsl"));
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Bella presentation"),
            layout: None,
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vertex",
                buffers: &[],
            },
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fragment",
                targets: &[Some(pixels.surface_texture_format().into())],
            }),
            multiview: None,
        });
        let bindings = Self::texture_bindings(&pixels, &pipeline);
        Ok(Self {
            pixels,
            pipeline,
            bindings,
            viewport: fit(extent, size),
            extent,
        })
    }

    fn texture_bindings(pixels: &Pixels, pipeline: &wgpu::RenderPipeline) -> wgpu::BindGroup {
        let device = pixels.device();
        let view = pixels.texture().create_view(&Default::default());
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            min_filter: wgpu::FilterMode::Nearest,
            mag_filter: wgpu::FilterMode::Nearest,
            ..Default::default()
        });
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("Bella fixed frame"),
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: wgpu::BindingResource::TextureView(&view),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: wgpu::BindingResource::Sampler(&sampler),
                },
            ],
        })
    }

    pub fn resize_frame(&mut self, extent: Extent, size: Size) -> Result<(), pixels::TextureError> {
        self.pixels.resize_surface(size.width, size.height)?;
        if self.extent != extent {
            let (width, height) = extent.dimensions();
            self.pixels.resize_buffer(width, height)?;
            self.bindings = Self::texture_bindings(&self.pixels, &self.pipeline);
            self.extent = extent;
        }
        self.viewport = fit(extent, size);
        Ok(())
    }

    pub fn frame_position(&self, x: f64, y: f64) -> Option<(i32, i32)> {
        frame_position(self.extent, self.viewport, x, y)
    }

    pub fn resize(&mut self, size: Size) -> Result<(), pixels::TextureError> {
        self.pixels.resize_surface(size.width, size.height)?;
        self.viewport = fit(self.extent, size);
        Ok(())
    }

    pub fn present(&self, elapsed: Option<&mut Option<Duration>>) -> Result<(), pixels::Error> {
        let [x, y, width, height] = self.viewport.map(|n| n as f32);
        let start = elapsed.as_ref().map(|_| Instant::now());
        let result = self.pixels.render_with(|encoder, surface, _| {
            let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Bella fitted image"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: surface,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: true,
                    },
                })],
                depth_stencil_attachment: None,
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bindings, &[]);
            pass.set_viewport(x, y, width, height, 0.0, 1.0);
            pass.draw(0..3, 0..1);
            Ok(())
        });
        if let Some((elapsed, start)) = elapsed.zip(start) {
            *elapsed = Instant::now().checked_duration_since(start);
        }
        result
    }
}
