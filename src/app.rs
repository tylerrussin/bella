use std::time::Duration;
use std::fmt;
use std::path::{Path, PathBuf};

use winit::event::{
    DeviceEvent,
    ElementState,
    VirtualKeyCode,
    WindowEvent,
};

use crate::camera::Camera;
use crate::geometry::Mesh;
use crate::input::InputState;
use crate::loader::texture::{Texture, TextureError, load_texture};
use crate::loader::{load_obj, obj::ObjError};
use crate::math::mat4::{identity, Mat4x4, Projection};
use crate::math::vec3::Vec3;
use crate::renderer::{Extent, LayoutError, RenderTarget, TextureView, renderer::render_mesh};

/// Code-level demo selection; relative paths resolve from the caller's working directory.
pub struct DemoConfig {
    pub mesh_path: PathBuf,
    pub texture_path: PathBuf,
    pub camera_position: Vec3,
    pub camera_yaw: f32,
    pub camera_pitch: f32,
    pub world: Mat4x4,
    pub vertical_fov_deg: f32,
    pub near: f32,
    pub far: f32,
}

impl DemoConfig {
    pub fn reference(root: impl AsRef<Path>) -> Self {
        Self {
            mesh_path: root.as_ref().join("assets/reference/scene.obj"),
            texture_path: root.as_ref().join("assets/reference/orientation.png"),
            camera_position: Vec3::new(0.0, 1.7, 0.0),
            camera_yaw: 0.0,
            camera_pitch: 0.0,
            world: identity(),
            vertical_fov_deg: 90.0,
            near: 0.1,
            far: 1000.0,
        }
    }
}

#[derive(Debug)]
pub enum StartupError {
    NonfiniteTransform,
    InvalidProjection,
    Obj(ObjError),
    Texture(TextureError),
}

impl fmt::Display for StartupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidProjection => return write!(f, "use a finite vertical FOV between 0 and 180 degrees and representable 0 < near < far in DemoConfig"),
            Self::NonfiniteTransform => return write!(f, "supply finite camera and world transform values in DemoConfig"),
            Self::Obj(error) => write!(f, "{error}; check the OBJ path/read access and supported triangular v/vt import format")?,
            Self::Texture(error) => write!(f, "{error}")?,
        }
        write!(f, "; run from the repository root with assets/reference/scene.obj and orientation.png restored from the source bundle (see assets/reference/README.md)")
    }
}

impl std::error::Error for StartupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::NonfiniteTransform | Self::InvalidProjection => return None,
            Self::Obj(error) => error,
            Self::Texture(error) => error,
        })
    }
}

pub struct App {
    extent: Extent,

    mesh: Mesh,
    camera: Camera,
    input: InputState,

    projection: Projection,
    depth_buffer: Vec<f32>,

    mouse_sensitivity: f32,
    movement_speed: f32,

    world: Mat4x4,

    texture: Texture,
}

impl App {
    pub fn new(extent: Extent, demo: &DemoConfig) -> Result<Self, StartupError> {
        let p = demo.camera_position;
        if ![p.x, p.y, p.z, p.w, demo.camera_yaw, demo.camera_pitch]
            .into_iter().all(f32::is_finite)
            || (0..4).any(|row| (0..4).any(|col| !demo.world.get(row, col).is_finite()))
        {
            return Err(StartupError::NonfiniteTransform);
        }

        let projection = Projection::new(
            demo.vertical_fov_deg,
            extent.height_over_width(),
            demo.near,
            demo.far,
        ).ok_or(StartupError::InvalidProjection)?;

        // Neither resource nor runtime state is published until both loads succeed.
        let mesh = load_obj(&demo.mesh_path).map_err(StartupError::Obj)?;
        let texture = load_texture(&demo.texture_path).map_err(StartupError::Texture)?;
        let mut camera = Camera::new(demo.camera_position);
        camera.yaw = demo.camera_yaw;
        camera.pitch = demo.camera_pitch;

        let depth_buffer =
            vec![f32::INFINITY; extent.pixels()];

        Ok(Self {
            extent,

            mesh,
            camera,
            input: InputState::new(),

            projection,
            depth_buffer,

            mouse_sensitivity: 0.0025,
            movement_speed: 5.0,

            world: demo.world.clone(),

            texture,
        })
    }

    pub fn handle_device_event(
        &mut self,
        event: &DeviceEvent,
    ) {
        self.input.handle_device_event(event);
    }

    pub fn handle_window_event(
        &mut self,
        event: &WindowEvent,
    ) -> bool {
        // Return true if the application should exit.
        match event {
            WindowEvent::CloseRequested => {
                return true;
            }

            WindowEvent::KeyboardInput {
                input: key_input,
                ..
            } => {
                if key_input.virtual_keycode
                    == Some(VirtualKeyCode::Escape)
                    && key_input.state == ElementState::Pressed
                {
                    return true;
                }
            }

            _ => {}
        }

        self.input.handle_window_event(event);

        false
    }

    #[cfg(test)]
    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    #[cfg(test)]
    pub fn input_mut(&mut self) -> &mut InputState {
        &mut self.input
    }

    /// Duration excludes negative and non-finite input. Discard time beyond 50 ms.
    pub fn update(&mut self, elapsed: Duration) {
        // Mouse look
        let (mouse_dx, mouse_dy) =
            self.input.take_mouse_delta();

        self.camera.rotate(
            -mouse_dx * self.mouse_sensitivity,
            -mouse_dy * self.mouse_sensitivity,
        );

        // Movement directions
        let forward = self.camera.forward();
        let right = self.camera.right();

        let dt = elapsed.min(Duration::from_millis(50)).as_secs_f32();
        let distance = self.movement_speed * dt;

        if self.input.forward {
            self.camera.position =
                self.camera.position + forward * distance;
        }

        if self.input.backward {
            self.camera.position =
                self.camera.position - forward * distance;
        }

        if self.input.right {
            self.camera.position =
                self.camera.position + right * distance;
        }

        if self.input.left {
            self.camera.position =
                self.camera.position - right * distance;
        }
    }

    pub fn render(&mut self, frame: &mut [u8]) -> Result<(), LayoutError> {
        let mut target = RenderTarget::new(self.extent, frame, &mut self.depth_buffer)?;
        let (width, height) = self.texture.dimensions();
        let texture = TextureView::new(width, height, self.texture.pixels())?;
        target.clear();
        render_mesh(
            &mut target,
            &self.mesh,
            self.camera.position,
            self.camera.look_direction(),
            &self.projection,
            &self.world,
            texture,
        );
        Ok(())
    }
}
