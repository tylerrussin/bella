use std::fmt;
use std::path::{Path, PathBuf};
use std::time::Duration;

use winit::event::{DeviceEvent, ElementState, MouseButton, VirtualKeyCode, WindowEvent};

use crate::camera::Camera;
use crate::geometry::Mesh;
use crate::input::{InputState, MovementKey};
use crate::loader::texture::{Texture, TextureError, decode_texture, load_texture};
use crate::loader::{
    load_obj,
    obj::{ObjError, parse_obj},
};
use crate::math::mat4::{
    Mat4x4, Projection, identity, multiply_matrix, rotation_x, rotation_z, translation,
};
use crate::math::vec3::Vec3;
use crate::renderer::{
    Extent, LayoutError, RenderTarget, TextureView, render_mesh, render_mesh_with_count,
};
use crate::replay::{Assets, Pose};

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
            Self::InvalidProjection => {
                return write!(
                    f,
                    "use a finite vertical FOV between 0 and 180 degrees and representable 0 < near < far in DemoConfig"
                );
            }
            Self::NonfiniteTransform => {
                return write!(
                    f,
                    "supply finite camera and world transform values in DemoConfig"
                );
            }
            Self::Obj(error) => write!(
                f,
                "{error}; check the OBJ path/read access and supported triangular v/vt import format"
            )?,
            Self::Texture(error) => write!(f, "{error}")?,
        }
        write!(
            f,
            "; run from the repository root with assets/reference/scene.obj and orientation.png restored from the source bundle (see assets/reference/README.md)"
        )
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
    Recapture,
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
    pub(crate) builder: Option<crate::builder::Builder>,

    mesh: Mesh,
    camera: Camera,
    input: InputState,
    navigation: Navigation,
    replaying: bool,

    projection: Projection,
    depth_buffer: Vec<f32>,

    mouse_sensitivity: f32,
    movement_speed: f32,
    walk_view_offset: f32,
    walk_vertical_velocity: f32,

    world: Mat4x4,

    texture: Texture,
}

impl App {
    pub fn new(extent: Extent, demo: &DemoConfig) -> Result<Self, StartupError> {
        Self::new_with_assets(extent, demo, None)
    }

    pub fn new_replay(
        extent: Extent,
        demo: &DemoConfig,
        assets: &Assets,
    ) -> Result<Self, StartupError> {
        Self::new_with_assets(extent, demo, Some(assets))
    }

    fn new_with_assets(
        extent: Extent,
        demo: &DemoConfig,
        assets: Option<&Assets>,
    ) -> Result<Self, StartupError> {
        let p = demo.camera_position;
        if ![p.x, p.y, p.z, p.w, demo.camera_yaw, demo.camera_pitch]
            .into_iter()
            .all(f32::is_finite)
            || (0..4).any(|row| (0..4).any(|col| !demo.world.get(row, col).is_finite()))
        {
            return Err(StartupError::NonfiniteTransform);
        }

        let projection = Projection::new(
            demo.vertical_fov_deg,
            extent.height_over_width(),
            demo.near,
            demo.far,
        )
        .ok_or(StartupError::InvalidProjection)?;

        // Neither resource nor runtime state is published until both loads succeed.
        let mesh = match assets {
            Some(assets) => parse_obj(assets.mesh(), &demo.mesh_path),
            None => load_obj(&demo.mesh_path),
        }
        .map_err(StartupError::Obj)?;
        let texture = match assets {
            Some(assets) => decode_texture(assets.texture(), &demo.texture_path),
            None => load_texture(&demo.texture_path),
        }
        .map_err(StartupError::Texture)?;
        let mut camera = Camera::new(demo.camera_position);
        camera.yaw = demo.camera_yaw;
        camera.pitch = demo.camera_pitch;

        let depth_buffer = vec![f32::INFINITY; extent.pixels()];

        Ok(Self {
            extent,
            builder: None,

            mesh,
            camera,
            input: InputState::new(),
            navigation: Navigation::Startup,
            replaying: assets.is_some(),

            projection,
            depth_buffer,

            mouse_sensitivity: 0.0025,
            movement_speed: 5.0,
            walk_view_offset: 0.0,
            walk_vertical_velocity: 0.0,

            world: demo.world.clone(),

            texture,
        })
    }

    pub fn new_builder(extent: Extent, path: PathBuf) -> Result<Self, String> {
        let textures = crate::scene::load_textures(Path::new("assets/textures/prototype"))?;
        Self::brush_with_textures(extent, path, textures)
    }

    pub(crate) fn brush_with_textures(
        extent: Extent,
        path: PathBuf,
        textures: Vec<crate::scene::Texture>,
    ) -> Result<Self, String> {
        if textures.is_empty() {
            return Err("No materials available".into());
        }
        if extent.dimensions().0 < 800 || extent.dimensions().1 < 600 {
            return Err("Brush workspace requires at least an 800x600 framebuffer".into());
        }
        let existing = path.try_exists().map_err(|e| e.to_string())?;
        let (doc, legacy) = if existing {
            crate::brush::Document::load(&path, &textures)?
        } else {
            (crate::brush_io::demonstration(&textures), false)
        };
        let target = if legacy {
            crate::brush_io::fresh_path(&path.with_extension("bbrush"))?
        } else {
            path.clone()
        };
        // Retain the legacy editor for compatibility and its independent regression tests.
        let level = crate::level::Level::starter(&textures);
        let mut app = Self::builder_from_legacy(extent, path, textures, level, false)?;
        let b = app.builder.as_mut().unwrap();
        b.brush = Some(crate::brush_editor::BrushEditor::new(
            doc,
            target,
            existing && !legacy,
        ));
        b.brush
            .as_mut()
            .unwrap()
            .set_workspace_size(extent.dimensions());
        Ok(app)
    }

    pub(crate) fn builder_with_textures(
        extent: Extent,
        path: PathBuf,
        textures: Vec<crate::scene::Texture>,
    ) -> Result<Self, String> {
        let existing = path.try_exists().map_err(|e| e.to_string())?;
        let level = if existing {
            crate::level::Level::load(&path, &textures)?
        } else {
            crate::level::Level::starter(&textures)
        };
        Self::builder_from_legacy(extent, path, textures, level, existing)
    }

    fn builder_from_legacy(
        extent: Extent,
        path: PathBuf,
        textures: Vec<crate::scene::Texture>,
        level: crate::level::Level,
        existing: bool,
    ) -> Result<Self, String> {
        let camera = Camera::new(level.spawn_position());
        let scene = level.build_scene(textures.len());
        Ok(Self {
            extent,
            mesh: Mesh { tris: Vec::new() },
            camera,
            input: InputState::new(),
            navigation: Navigation::Startup,
            replaying: false,
            projection: Projection::new(90.0, extent.height_over_width(), 0.1, 1000.0).unwrap(),
            depth_buffer: vec![f32::INFINITY; extent.pixels()],
            mouse_sensitivity: 0.0025,
            movement_speed: 5.0,
            walk_view_offset: 0.0,
            walk_vertical_velocity: 0.0,
            world: identity(),
            texture: Texture::from_rgba8("builder", 1, 1, vec![255; 4])
                .map_err(|e| e.to_string())?,
            builder: Some(crate::builder::Builder {
                editor: crate::editor::Editor::new(level, path, existing),
                brush: None,
                textures,
                scene,
                mode: crate::builder::Mode::Edit,
                ctrl: false,
                keys: Default::default(),
            }),
        })
    }

    /// Builder raster resolution follows the window; reference/replay stays fixed.
    pub fn resize_builder_frame(&mut self, extent: Extent) {
        let Some(editor) = self.builder.as_mut().and_then(|b| b.brush.as_mut()) else {
            return;
        };
        if self.extent == extent {
            return;
        }
        editor.set_workspace_size(extent.dimensions());
        self.extent = extent;
        self.depth_buffer = vec![f32::INFINITY; extent.pixels()];
        self.projection = Projection::new(90., extent.height_over_width(), 0.1, 1000.).unwrap();
    }

    pub fn pointer(&mut self, point: Option<(i32, i32)>) {
        if let Some(b) = &mut self.builder {
            if b.mode == crate::builder::Mode::Edit {
                let (x, y) = point.unwrap_or((-1, -1));
                if let Some(e) = &mut b.brush {
                    e.pointer((x, y));
                    e.refresh_model(&b.textures);
                } else {
                    b.editor.pointer(x, y);
                }
            }
        }
    }

    fn enter_preview(&mut self) -> HostAction {
        let recapture = self.capture_mode().is_some();
        self.walk_view_offset = 0.0;
        self.walk_vertical_velocity = 0.0;
        let Some(b) = &mut self.builder else {
            return HostAction::None;
        };
        if let Some(e) = &mut b.brush {
            if e.command.is_some() || e.help || e.palette {
                e.status = "Close the panel before entering preview".into();
                return HostAction::None;
            }
            e.interrupt();
            if let Err(error) = e.doc.validate() {
                e.status = error;
                return HostAction::None;
            }
            b.scene = e.doc.scene(&b.textures);
            self.camera = Camera::new(crate::brush::vec(e.doc.spawn));
            b.mode = crate::builder::Mode::Preview;
            b.ctrl = false;
            self.input.clear();
            let action = self.request_capture();
            return if recapture {
                HostAction::Recapture
            } else {
                action
            };
        }
        b.editor.finish_stroke();
        if let Err(e) = b.editor.level.validate(b.textures.len()) {
            b.editor.status = e;
            return HostAction::None;
        }
        b.scene = b.editor.level.build_scene(b.textures.len());
        self.camera = Camera::new(b.editor.level.spawn_position());
        b.mode = crate::builder::Mode::Preview;
        b.ctrl = false;
        self.input.clear();
        self.request_capture()
    }

    fn edit_event(&mut self, event: &WindowEvent) -> Option<HostAction> {
        use crate::builder::Mode;
        let b = self.builder.as_mut()?;
        if b.brush.is_some() {
            let e = b.brush.as_mut().unwrap();
            match event {
                WindowEvent::ModifiersChanged(m) => {
                    b.ctrl = m.ctrl();
                    e.modifiers(m.shift(), m.alt());
                }
                WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => {
                    e.interrupt();
                    if b.mode == Mode::Edit {
                        self.input.clear();
                        self.navigation = Navigation::WaitingForClick;
                        return Some(HostAction::Release);
                    }
                }
                WindowEvent::ReceivedCharacter(c) if b.mode == Mode::Edit => {
                    e.text(*c, &b.textures);
                    return Some(HostAction::None);
                }
                WindowEvent::MouseWheel { delta, .. } if b.mode == Mode::Edit => {
                    let amount = match delta {
                        winit::event::MouseScrollDelta::LineDelta(_, y) => *y as f64,
                        winit::event::MouseScrollDelta::PixelDelta(p) => p.y / 30.,
                    };
                    if e.modeling_distance_active() {
                        self.input.clear_strafe();
                    }
                    if self.input.wasd_held()
                        && e.camera_controls_active()
                        && !b.ctrl
                        && !e.alt_pressed()
                        && self.navigation != Navigation::Unfocused
                    {
                        e.adjust_camera_speed(amount);
                    } else {
                        e.wheel(amount);
                    }
                    e.refresh_model(&b.textures);
                    return Some(HostAction::None);
                }
                WindowEvent::Focused(false) => {
                    e.interrupt();
                    b.ctrl = false;
                }
                WindowEvent::CursorLeft { .. } => {}
                WindowEvent::Focused(true) if b.mode == Mode::Edit => {
                    self.navigation = Navigation::WaitingForClick;
                    return Some(HostAction::None);
                }
                WindowEvent::CloseRequested => {
                    if e.request_exit() {
                        return Some(self.exit());
                    }
                    if b.mode == Mode::Preview {
                        b.mode = Mode::Edit;
                        self.input.clear();
                        self.navigation = Navigation::WaitingForClick;
                        return Some(HostAction::Release);
                    }
                    return Some(HostAction::None);
                }
                WindowEvent::MouseInput { button, state, .. } if b.mode == Mode::Edit => {
                    if *state == ElementState::Pressed && *button == MouseButton::Left {
                        if let Some(key) = e.host_click() {
                            if key == VirtualKeyCode::Tab {
                                return Some(self.enter_preview());
                            }
                        }
                    }
                    e.mouse(
                        *button,
                        *state == ElementState::Pressed,
                        b.ctrl,
                        &b.textures,
                    );
                    return Some(HostAction::None);
                }
                _ => {}
            }
            return None;
        }
        match event {
            WindowEvent::ModifiersChanged(m) => {
                b.ctrl = m.ctrl();
            }
            WindowEvent::Focused(false) => {
                b.editor.finish_stroke();
                b.editor.pointer(-1, -1);
                b.ctrl = false;
            }
            WindowEvent::CursorLeft { .. } => {
                b.editor.pointer(-1, -1);
            }
            WindowEvent::Focused(true) if b.mode == Mode::Edit => {
                self.navigation = Navigation::WaitingForClick;
                return Some(HostAction::None);
            }
            WindowEvent::CloseRequested => {
                if b.editor.request_exit() {
                    return Some(self.exit());
                }
                if b.mode == Mode::Preview {
                    b.mode = Mode::Edit;
                    self.input.clear();
                    self.navigation = Navigation::WaitingForClick;
                    return Some(HostAction::Release);
                }
                return Some(HostAction::None);
            }
            WindowEvent::MouseInput { button, state, .. } if b.mode == Mode::Edit => {
                if *button == MouseButton::Left && *state == ElementState::Pressed {
                    if let Some(key) = b.editor.click_action() {
                        if key == VirtualKeyCode::Tab {
                            return Some(self.enter_preview());
                        }
                        b.editor.key(key, b.ctrl, &b.textures);
                        return Some(HostAction::None);
                    }
                }
                b.editor
                    .mouse(*button, *state == ElementState::Pressed, b.textures.len());
                return Some(HostAction::None);
            }
            _ => {}
        }
        None
    }

    pub fn handle_device_event(&mut self, event: &DeviceEvent) {
        if !self.replaying && self.capture_mode().is_some() {
            self.input.handle_device_event(event);
        }
    }

    pub fn handle_window_event(&mut self, event: &WindowEvent) -> HostAction {
        if let Some(action) = self.edit_event(event) {
            return action;
        }
        match event {
            WindowEvent::CloseRequested => self.exit(),
            WindowEvent::KeyboardInput {
                input,
                is_synthetic,
                ..
            } => match input.virtual_keycode {
                Some(code) => self.handle_key(code, input.state, *is_synthetic),
                None => HostAction::None,
            },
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
        if state == ElementState::Released {
            self.input.handle_key(code, state, synthetic, false);
        }
        if let Some(b) = &mut self.builder {
            let fresh = if state == ElementState::Released {
                b.keys.remove(&code);
                false
            } else {
                b.keys.insert(code)
            };
            if state == ElementState::Pressed && fresh && !synthetic {
                if b.mode == crate::builder::Mode::Edit {
                    if let Some(e) = &mut b.brush {
                        if e.text_active() && code != VirtualKeyCode::Escape {
                            e.key(code, b.ctrl, &b.textures);
                            self.input.clear();
                            self.input.handle_key(code, state, synthetic, false);
                            return HostAction::None;
                        }
                    }
                    if code == VirtualKeyCode::Tab {
                        return self.enter_preview();
                    }
                    if let Some(e) = &mut b.brush {
                        let movement = matches!(
                            code,
                            VirtualKeyCode::W
                                | VirtualKeyCode::A
                                | VirtualKeyCode::S
                                | VirtualKeyCode::D
                                | VirtualKeyCode::Q
                                | VirtualKeyCode::E
                        );
                        let distance_key = e.modeling_distance_active()
                            && matches!(code, VirtualKeyCode::A | VirtualKeyCode::D);
                        if e.modeling_distance_active() {
                            self.input.clear_strafe();
                        }
                        let active = !distance_key
                            && e.camera_controls_active()
                            && !b.ctrl
                            && !e.alt_pressed()
                            && self.navigation != Navigation::Unfocused;
                        self.input.handle_key(code, state, synthetic, active);
                        if movement && !distance_key && !b.ctrl && !e.alt_pressed() {
                            return HostAction::None;
                        }
                        if code == VirtualKeyCode::Escape {
                            return if e.request_exit() {
                                self.exit()
                            } else {
                                HostAction::None
                            };
                        }
                        e.key(code, b.ctrl, &b.textures);
                        return HostAction::None;
                    }
                    if code == VirtualKeyCode::Escape {
                        return if b.editor.request_exit() {
                            self.exit()
                        } else {
                            HostAction::None
                        };
                    }
                    b.editor.key(code, b.ctrl, &b.textures);
                } else if code == VirtualKeyCode::Space && b.brush.is_some() {
                    let e = b.brush.as_ref().unwrap();
                    let p = self.camera.position;
                    if matches!(self.navigation, Navigation::Active(_))
                        && !e.flight
                        && self.walk_vertical_velocity <= 0.0
                        && e.doc.walk_grounded([p.x as f64, p.y as f64, p.z as f64])
                    {
                        self.walk_vertical_velocity = 6.5;
                        self.walk_view_offset = 0.0;
                    }
                } else if code == VirtualKeyCode::G && b.brush.is_some() {
                    let e = b.brush.as_mut().unwrap();
                    if e.flight
                        && !e.doc.clear_at([
                            self.camera.position.x as f64,
                            self.camera.position.y as f64,
                            self.camera.position.z as f64,
                        ])
                    {
                        e.status = "Move into clear space before enabling walking".into();
                    } else {
                        e.flight = !e.flight;
                        self.walk_view_offset = 0.0;
                        self.walk_vertical_velocity = 0.0;
                    }
                } else if code == VirtualKeyCode::Escape {
                    b.mode = crate::builder::Mode::Edit;
                    b.ctrl = false;
                    b.editor.finish_stroke();
                    self.input.clear();
                    self.navigation = Navigation::WaitingForClick;
                    return HostAction::Release;
                }
            }
            let active = b.mode == crate::builder::Mode::Preview
                && matches!(self.navigation, Navigation::Active(_));
            self.input.handle_key(code, state, synthetic, active);
            return HostAction::None;
        }
        if code == VirtualKeyCode::Escape && state == ElementState::Pressed {
            return self.exit();
        }
        // Track release eligibility during replay without granting movement.
        let active = !self.replaying && self.capture_mode().is_some();
        self.input.handle_key(code, state, synthetic, active);
        HostAction::None
    }

    pub fn left_press(&mut self) -> HostAction {
        if self
            .builder
            .as_ref()
            .is_some_and(|b| b.mode == crate::builder::Mode::Edit)
        {
            return HostAction::None;
        }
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
        self.walk_vertical_velocity = 0.0;
        self.navigation = match mode {
            Some(mode) => Navigation::Active(mode),
            None => Navigation::WaitingForClick,
        };
        true
    }

    pub fn suspend_navigation(&mut self) -> HostAction {
        self.walk_vertical_velocity = 0.0;
        self.walk_view_offset = 0.0;
        if let Some(b) = &mut self.builder {
            b.editor.finish_stroke();
            if let Some(e) = &mut b.brush {
                e.interrupt();
            }
            b.ctrl = false;
        }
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
        if self.replaying {
            return;
        }
        if let Some(b) = &mut self.builder {
            if b.mode == crate::builder::Mode::Edit {
                if let Some(e) = &mut b.brush {
                    self.input.take_mouse_delta();
                    if e.modeling_distance_active() {
                        self.input.clear_strafe();
                    }
                    if self.navigation != Navigation::Unfocused
                        && e.camera_controls_active()
                        && !b.ctrl
                        && !e.alt_pressed()
                    {
                        if self.input.movement_held() {
                            let dt = elapsed.min(Duration::from_millis(50)).as_secs_f32();
                            let speed = e.camera_speed * if e.shift_pressed() { 3. } else { 1. };
                            self.input.move_camera(&mut e.camera, dt, speed);
                            e.camera_moved();
                        }
                    } else {
                        self.input.clear();
                    }
                    return;
                }
            }
        }
        if self.capture_mode().is_none() {
            return;
        }

        if let Some(b) = &mut self.builder {
            if let Some(e) = &mut b.brush {
                let dt = elapsed.min(Duration::from_millis(50)).as_secs_f32();
                let shift = e.shift_pressed();
                if e.flight {
                    self.input.fly(
                        &mut self.camera,
                        dt,
                        self.movement_speed * if shift { 3. } else { 1. },
                        self.mouse_sensitivity,
                    );
                    return;
                }
            }
        }
        // Mouse look
        let (mouse_dx, mouse_dy) = self.input.take_mouse_delta();

        self.camera.rotate(
            -mouse_dx * self.mouse_sensitivity,
            -mouse_dy * self.mouse_sensitivity,
        );

        let before = self.camera.position;
        // Movement directions
        let forward = if self
            .builder
            .as_ref()
            .is_some_and(|b| b.brush.as_ref().is_some_and(|e| e.flight))
        {
            self.camera.look_direction()
        } else {
            self.camera.forward()
        };
        let right = self.camera.right();

        let dt = elapsed.min(Duration::from_millis(50)).as_secs_f32();
        let distance = self.movement_speed * dt;

        if self.input.forward == MovementKey::Held {
            self.camera.position = self.camera.position + forward * distance;
        }

        if self.input.backward == MovementKey::Held {
            self.camera.position = self.camera.position - forward * distance;
        }

        if self.input.right == MovementKey::Held {
            self.camera.position = self.camera.position + right * distance;
        }

        if self.input.left == MovementKey::Held {
            self.camera.position = self.camera.position - right * distance;
        }
        if let Some(b) = &self.builder {
            let wanted = self.camera.position;
            if let Some(e) = &b.brush {
                if e.flight {
                    let up = (self.input.up == MovementKey::Held) as i32
                        - (self.input.down == MovementKey::Held) as i32;
                    self.camera.position.y += up as f32 * distance;
                } else {
                    // Small physics slices keep gravity/jumps consistent at different FPS.
                    let slices = (dt / (1.0 / 120.0)).ceil().max(1.0) as usize;
                    let h = dt / slices as f32;
                    let dx = (wanted.x - before.x) as f64 / slices as f64;
                    let dz = (wanted.z - before.z) as f64 / slices as f64;
                    let mut position = [before.x as f64, before.y as f64, before.z as f64];
                    let mut stair_rise = 0.0f32;
                    for _ in 0..slices {
                        let grounded = e.doc.walk_grounded(position);
                        if grounded && self.walk_vertical_velocity < 0.0 {
                            self.walk_vertical_velocity = 0.0;
                        }
                        let velocity = self.walk_vertical_velocity;
                        self.walk_vertical_velocity = (velocity - 20.0 * h).max(-30.0);
                        let vertical = (velocity + self.walk_vertical_velocity) * 0.5 * h;
                        let next = e.doc.walk(position, [dx, vertical as f64, dz]);
                        let rise = (next[1] - position[1]) as f32;
                        let landed = e.doc.walk_grounded(next);
                        if (self.walk_vertical_velocity <= 0.0 && landed)
                            || (velocity > 0.0 && rise < vertical - 0.0001)
                        {
                            self.walk_vertical_velocity = 0.0;
                        }
                        let correction = rise - vertical;
                        if grounded && landed && velocity <= 0.0 && correction.abs() > 0.005 {
                            stair_rise += correction;
                        }
                        position = next;
                    }
                    self.camera.position = crate::brush::vec(position);
                    self.walk_view_offset = (self.walk_view_offset - stair_rise).clamp(-0.5, 0.5);
                    self.walk_view_offset *= (-14.0 * dt).exp();
                }
            } else {
                self.camera.position = crate::builder::move_player(
                    &b.editor.level,
                    before,
                    wanted.x - before.x,
                    wanted.z - before.z,
                );
            }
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
        let captured = self.capture_mode().is_some();
        if let Some(b) = &mut self.builder {
            if b.mode == crate::builder::Mode::Edit {
                if frame.len() != self.extent.pixels() * 4 {
                    return Err(LayoutError::FrameLength);
                }
                if let Some(e) = &mut b.brush {
                    e.render(frame, self.extent.dimensions(), &b.textures);
                } else {
                    b.editor
                        .render(frame, self.extent.dimensions(), &b.textures);
                }
                return Ok(0);
            }
            let mut target = RenderTarget::new(self.extent, frame, &mut self.depth_buffer)?;
            target.clear();
            let mut view_camera = Camera::new(self.camera.position);
            view_camera.yaw = self.camera.yaw;
            view_camera.pitch = self.camera.pitch;
            if let Some(e) = b.brush.as_ref().filter(|e| !e.flight) {
                let mut offset = self.walk_view_offset;
                let p = self.camera.position;
                let origin = [p.x as f64, p.y as f64, p.z as f64];
                let direction = [0.0, offset.signum() as f64, 0.0];
                // The eased eye must not cross a nearby ceiling or surface.
                for brush in &e.doc.brushes {
                    if let Some((distance, _)) = brush.ray(origin, direction) {
                        offset =
                            offset.signum() * offset.abs().min((distance as f32 - 0.01).max(0.0));
                    }
                }
                view_camera.position.y += offset;
            }
            b.scene
                .render(&b.textures, &view_camera, &self.projection, &mut target)?;
            let mut c = crate::editor::ui::Canvas {
                frame,
                width: self.extent.dimensions().0,
                height: self.extent.dimensions().1,
            };
            c.rect(
                0,
                0,
                self.extent.dimensions().0 as i32,
                24,
                crate::editor::ui::BACKGROUND,
            );
            c.text(
                12,
                8,
                if captured {
                    "PREVIEW / WASD MOUSE / SPACE JUMP / Q E FLY / G WALK-FLY / ESC EDIT"
                } else {
                    "PREVIEW / CLICK TO CAPTURE / ESC: EDIT"
                },
                1,
                crate::editor::ui::INK,
            );
            return Ok(0);
        }
        let mut target = RenderTarget::new(self.extent, frame, &mut self.depth_buffer)?;
        let (width, height) = self.texture.dimensions();
        let texture = TextureView::new(width, height, self.texture.pixels())?;
        target.clear();
        let position = self.camera.position;
        let direction = self.camera.look_direction();
        if COUNT {
            Ok(render_mesh_with_count::<true>(
                &mut target,
                &self.mesh,
                position,
                direction,
                &self.projection,
                &self.world,
                texture,
            ))
        } else {
            render_mesh(
                &mut target,
                &self.mesh,
                position,
                direction,
                &self.projection,
                &self.world,
                texture,
            );
            Ok(0)
        }
    }
}
