use std::time::Duration;
use std::fmt;
use std::path::{Path, PathBuf};

use winit::event::{
    DeviceEvent,
    ElementState,
    MouseButton,
    VirtualKeyCode,
    WindowEvent,
};

use crate::camera::Camera;
use crate::geometry::Mesh;
use crate::input::{InputState, MovementKey};
use crate::loader::texture::{Texture, TextureError, decode_texture, load_texture};
use crate::loader::{load_obj, obj::{ObjError, parse_obj}};
use crate::math::mat4::{
    identity, multiply_matrix, rotation_x, rotation_z, translation, Mat4x4, Projection,
};
use crate::math::vec3::Vec3;
use crate::replay::{Assets, Pose};
use crate::renderer::{
    Extent, LayoutError, RenderTarget, TextureView, render_mesh, render_mesh_with_count,
};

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
    /// Optional placement for the legacy local mesh. Row vectors rotate about
    /// X, then Z (radians), then translate 16 units along +Z.
    pub fn legacy_world(theta: f32) -> Mat4x4 {
        let rotation = multiply_matrix(&rotation_x(theta), &rotation_z(theta * 0.5));
        multiply_matrix(&rotation, &translation(0.0, 0.0, 16.0))
    }

    pub fn reference(root: impl AsRef<Path>) -> Self {
        Self {
            mesh_path: root.as_ref().join("assets/reference/scene.obj"),
            texture_path: root.as_ref().join("assets/reference/orientation.png"),
            camera_position: Vec3::point(0.0, 1.7, 0.0),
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

#[derive(Debug, PartialEq)]
pub enum HostAction {
    None,
    Capture,
    Release,
    Exit,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub enum CaptureMode {
    Locked,
    Confined,
}

#[derive(PartialEq)]
enum Navigation {
    Startup,
    Unfocused,
    WaitingForClick,
    CapturePending,
    Active(CaptureMode),
}

pub struct App {
    extent: Extent,

    mesh: Mesh,
    camera: Camera,
    input: InputState,
    navigation: Navigation,
    replaying: bool,

    projection: Projection,
    depth_buffer: Vec<f32>,

    mouse_sensitivity: f32,
    movement_speed: f32,

    world: Mat4x4,

    texture: Texture,
}

impl App {
    pub fn new(extent: Extent, demo: &DemoConfig) -> Result<Self, StartupError> {
        Self::new_with_assets(extent, demo, None)
    }

    pub fn new_replay(extent: Extent, demo: &DemoConfig, assets: &Assets) -> Result<Self, StartupError> {
        Self::new_with_assets(extent, demo, Some(assets))
    }

    fn new_with_assets(
        extent: Extent,
        demo: &DemoConfig,
        assets: Option<&Assets>,
    ) -> Result<Self, StartupError> {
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
        let mesh = match assets {
            Some(assets) => parse_obj(assets.mesh(), &demo.mesh_path),
            None => load_obj(&demo.mesh_path),
        }.map_err(StartupError::Obj)?;
        let texture = match assets {
            Some(assets) => decode_texture(assets.texture(), &demo.texture_path),
            None => load_texture(&demo.texture_path),
        }.map_err(StartupError::Texture)?;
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
            navigation: Navigation::Startup,
            replaying: assets.is_some(),

            projection,
            depth_buffer,

            mouse_sensitivity: 0.0025,
            movement_speed: 5.0,

            world: demo.world.clone(),

            texture,
        })
    }

    pub fn handle_device_event(&mut self, event: &DeviceEvent) {
        if !self.replaying && self.capture_mode().is_some() {
            self.input.handle_device_event(event);
        }
    }

    pub fn handle_window_event(&mut self, event: &WindowEvent) -> HostAction {
        match event {
            WindowEvent::CloseRequested => self.exit(),
            WindowEvent::KeyboardInput { input, is_synthetic, .. } => {
                match input.virtual_keycode {
                    Some(code) => self.handle_key(code, input.state, *is_synthetic),
                    None => HostAction::None,
                }
            }
            WindowEvent::Focused(false) => {
                self.input.clear();
                self.navigation = Navigation::Unfocused;
                HostAction::Release
            }
            WindowEvent::Focused(true) if self.navigation == Navigation::Startup => {
                self.request_capture()
            }
            WindowEvent::Focused(true) if self.navigation == Navigation::Unfocused => {
                self.navigation = Navigation::WaitingForClick;
                HostAction::None
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state: ElementState::Pressed,
                ..
            } => self.left_press(),
            _ => HostAction::None,
        }
    }

    pub fn handle_key(
        &mut self,
        code: VirtualKeyCode,
        state: ElementState,
        synthetic: bool,
    ) -> HostAction {
        if code == VirtualKeyCode::Escape && state == ElementState::Pressed {
            return self.exit();
        }
        // Track release eligibility during replay without granting movement.
        let active = !self.replaying && self.capture_mode().is_some();
        self.input.handle_key(code, state, synthetic, active);
        HostAction::None
    }

    pub fn left_press(&mut self) -> HostAction {
        if self.navigation == Navigation::WaitingForClick {
            self.request_capture()
        } else {
            HostAction::None
        }
    }

    fn request_capture(&mut self) -> HostAction {
        self.navigation = Navigation::CapturePending;
        HostAction::Capture
    }

    pub fn capture_mode(&self) -> Option<CaptureMode> {
        match self.navigation {
            Navigation::Active(mode) => Some(mode),
            _ => None,
        }
    }

    pub fn capture_pending(&self) -> bool {
        self.navigation == Navigation::CapturePending
    }

    // The host resolves each request synchronously before dispatching another event.
    pub fn capture_result(&mut self, mode: Option<CaptureMode>) -> bool {
        if !self.capture_pending() {
            return false;
        }
        self.input.clear();
        self.navigation = match mode {
            Some(mode) => Navigation::Active(mode),
            None => Navigation::WaitingForClick,
        };
        true
    }

    pub fn suspend_navigation(&mut self) -> HostAction {
        self.input.clear();
        self.navigation = match self.navigation {
            Navigation::Startup | Navigation::Unfocused => Navigation::Unfocused,
            _ => Navigation::WaitingForClick,
        };
        HostAction::Release
    }

    pub fn exit(&mut self) -> HostAction {
        self.input.clear();
        self.navigation = Navigation::Unfocused;
        HostAction::Exit
    }

    #[cfg(test)]
    pub fn camera(&self) -> &Camera {
        &self.camera
    }

    pub fn replaying(&self) -> bool {
        self.replaying
    }

    pub fn end_replay(&mut self) -> HostAction {
        self.replaying = false;
        self.suspend_navigation()
    }

    pub fn apply_replay_pose(&mut self, pose: Pose) {
        self.camera.position = pose.position;
        self.camera.yaw = pose.yaw;
        self.camera.pitch = pose.pitch;
    }

    /// Duration excludes negative and non-finite input. Discard time beyond 50 ms.
    pub fn update(&mut self, elapsed: Duration) {
        if self.replaying || self.capture_mode().is_none() {
            return;
        }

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

        if self.input.forward == MovementKey::Held {
            self.camera.position =
                self.camera.position + forward * distance;
        }

        if self.input.backward == MovementKey::Held {
            self.camera.position =
                self.camera.position - forward * distance;
        }

        if self.input.right == MovementKey::Held {
            self.camera.position =
                self.camera.position + right * distance;
        }

        if self.input.left == MovementKey::Held {
            self.camera.position =
                self.camera.position - right * distance;
        }
    }

    pub fn asset_metrics(&self) -> (usize, (u32, u32), usize) {
        (
            self.mesh.tris.len(),
            self.texture.dimensions(),
            self.texture.pixels().len(),
        )
    }

    pub fn source_mesh_bounds(&self) -> [(f32, f32); 3] {
        let mut bounds = [(f32::INFINITY, f32::NEG_INFINITY); 3];
        for point in self.mesh.tris.iter().flat_map(|triangle| &triangle.p) {
            for ((min, max), value) in bounds.iter_mut().zip([point.x, point.y, point.z]) {
                *min = min.min(value);
                *max = max.max(value);
            }
        }
        bounds
    }

    pub fn render(&mut self, frame: &mut [u8]) -> Result<(), LayoutError> {
        self.render_frame::<false>(frame).map(|_| ())
    }

    pub fn render_counted(&mut self, frame: &mut [u8]) -> Result<usize, LayoutError> {
        self.render_frame::<true>(frame)
    }

    fn render_frame<const COUNT: bool>(&mut self, frame: &mut [u8]) -> Result<usize, LayoutError> {
        let mut target = RenderTarget::new(self.extent, frame, &mut self.depth_buffer)?;
        let (width, height) = self.texture.dimensions();
        let texture = TextureView::new(width, height, self.texture.pixels())?;
        target.clear();
        let position = self.camera.position;
        let direction = self.camera.look_direction();
        if COUNT {
            Ok(render_mesh_with_count::<true>(
                &mut target, &self.mesh, position, direction, &self.projection, &self.world, texture,
            ))
        } else {
            render_mesh(
                &mut target, &self.mesh, position, direction, &self.projection, &self.world, texture,
            );
            Ok(0)
        }
    }
}
