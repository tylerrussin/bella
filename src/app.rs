use std::time::Instant;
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
use crate::math::mat4::{identity, make_projection, Mat4x4};
use crate::math::vec3::Vec3;
use crate::renderer::{reset_screen, renderer::render_mesh};

/// Code-level demo selection; relative paths resolve from the caller's working directory.
pub struct DemoConfig {
    pub mesh_path: PathBuf,
    pub texture_path: PathBuf,
    pub camera_position: Vec3,
    pub camera_yaw: f32,
    pub camera_pitch: f32,
    pub world: Mat4x4,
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
        }
    }
}

#[derive(Debug)]
pub enum StartupError {
    Obj(ObjError),
    Texture(TextureError),
}

impl fmt::Display for StartupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Obj(error) => write!(f, "{error}; check the OBJ path/read access and supported triangular v/vt import format")?,
            Self::Texture(error) => write!(f, "{error}")?,
        }
        write!(f, "; run from the repository root with assets/reference/scene.obj and orientation.png restored from the source bundle (see assets/reference/README.md)")
    }
}

impl std::error::Error for StartupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Obj(error) => error,
            Self::Texture(error) => error,
        })
    }
}

pub struct App {
    pub width: u32,
    pub height: u32,

    mesh: Mesh,
    camera: Camera,
    input: InputState,

    projection: Mat4x4,
    depth_buffer: Vec<f32>,

    mouse_sensitivity: f32,
    movement_speed: f32,

    last_frame: Instant,

    world: Mat4x4,

    texture: Texture,
}

impl App {
    pub fn new(width: u32, height: u32, demo: &DemoConfig) -> Result<Self, StartupError> {
        // Neither resource nor runtime state is published until both loads succeed.
        let mesh = load_obj(&demo.mesh_path).map_err(StartupError::Obj)?;
        let texture = load_texture(&demo.texture_path).map_err(StartupError::Texture)?;
        let mut camera = Camera::new(demo.camera_position);
        camera.yaw = demo.camera_yaw;
        camera.pitch = demo.camera_pitch;

        let projection = make_projection(
            90.0,
            height as f32 / width as f32,
            0.1,
            1000.0,
        );

        let depth_buffer =
            vec![f32::INFINITY; (width * height) as usize];

        Ok(Self {
            width,
            height,

            mesh,
            camera,
            input: InputState::new(),

            projection,
            depth_buffer,

            mouse_sensitivity: 0.0025,
            movement_speed: 5.0,

            last_frame: Instant::now(),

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

    pub fn update(&mut self) {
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

        // Delta time
        let now = Instant::now();

        let dt = now
            .duration_since(self.last_frame)
            .as_secs_f32()
            .min(0.05);

        self.last_frame = now;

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

        // Gravity experiments can eventually go here.
        //
        // if self.camera.position.y >= 0.0
        //     || self.camera.position.z > 20.0
        // {
        //     self.camera.position.y -= 0.1;
        // }
    }

    pub fn render(&mut self, frame: &mut [u8]) {
        let (texture_width, texture_height) = self.texture.dimensions();
        reset_screen(frame);
        self.depth_buffer.fill(f32::INFINITY);
        render_mesh(
            frame,
            &mut self.depth_buffer,
            &self.mesh,
            self.camera.position,
            self.camera.look_direction(),
            &self.projection,
            &self.world,
            self.width,
            self.height,
            self.texture.pixels(),
            texture_width,
            texture_height,
        );
    }
}
