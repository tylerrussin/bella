use winit::event::{DeviceEvent, ElementState, VirtualKeyCode};

#[derive(Default, PartialEq)]
pub enum MovementKey {
    #[default]
    Ready,
    Held,
    AwaitRelease,
}

#[derive(Default)]
pub struct InputState {
    pub forward: MovementKey,
    pub backward: MovementKey,
    pub left: MovementKey,
    pub right: MovementKey,
    pub up: MovementKey,
    pub down: MovementKey,
    mouse_dx: f32,
    mouse_dy: f32,
}

impl InputState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn clear(&mut self) {
        for key in [
            &mut self.forward,
            &mut self.backward,
            &mut self.left,
            &mut self.right,
            &mut self.up,
            &mut self.down,
        ] {
            if *key == MovementKey::Held {
                *key = MovementKey::AwaitRelease;
            }
        }
        self.take_mouse_delta();
    }

    /// Modeling reserves A/D; require release before these keys can strafe again.
    pub fn clear_strafe(&mut self) {
        for key in [&mut self.left, &mut self.right] {
            if *key == MovementKey::Held {
                *key = MovementKey::AwaitRelease;
            }
        }
    }

    pub fn handle_key(
        &mut self,
        keycode: VirtualKeyCode,
        state: ElementState,
        synthetic: bool,
        active: bool,
    ) {
        let key = match keycode {
            VirtualKeyCode::W => &mut self.forward,
            VirtualKeyCode::S => &mut self.backward,
            VirtualKeyCode::A => &mut self.left,
            VirtualKeyCode::D => &mut self.right,
            VirtualKeyCode::E => &mut self.up,
            VirtualKeyCode::Q => &mut self.down,
            _ => return,
        };

        // winit 0.28 has no repeat flag. Only a real release rearms a held key.
        match state {
            ElementState::Released if !synthetic => *key = MovementKey::Ready,
            ElementState::Released if *key == MovementKey::Held => *key = MovementKey::AwaitRelease,
            ElementState::Pressed if *key == MovementKey::Ready => {
                *key = if active && !synthetic {
                    MovementKey::Held
                } else {
                    MovementKey::AwaitRelease
                };
            }
            _ => {}
        }
    }

    pub fn handle_device_event(&mut self, event: &DeviceEvent) {
        if let DeviceEvent::MouseMotion { delta } = event {
            self.mouse_dx += delta.0 as f32;
            self.mouse_dy += delta.1 as f32;
        }
    }

    pub fn wasd_held(&self) -> bool {
        [&self.forward, &self.backward, &self.left, &self.right]
            .into_iter()
            .any(|key| *key == MovementKey::Held)
    }
    pub fn movement_held(&self) -> bool {
        self.wasd_held() || self.up == MovementKey::Held || self.down == MovementKey::Held
    }
    pub fn take_mouse_delta(&mut self) -> (f32, f32) {
        let delta = (self.mouse_dx, self.mouse_dy);

        self.mouse_dx = 0.0;
        self.mouse_dy = 0.0;

        delta
    }
}

impl InputState {
    /// Captured Preview flight; free-cursor Edit uses move_camera directly.
    pub fn fly(
        &mut self,
        camera: &mut crate::camera::Camera,
        dt: f32,
        speed: f32,
        sensitivity: f32,
    ) {
        let (dx, dy) = self.take_mouse_delta();
        camera.rotate(-dx * sensitivity, -dy * sensitivity);
        self.move_camera(camera, dt, speed);
    }
    /// Editor movement leaves mouse-look and pitch untouched.
    pub fn move_camera(&self, camera: &mut crate::camera::Camera, dt: f32, speed: f32) {
        let forward = camera.look_direction();
        let right = camera.right();
        let distance = dt * speed;
        let f = (self.forward == MovementKey::Held) as i32
            - (self.backward == MovementKey::Held) as i32;
        let r = (self.right == MovementKey::Held) as i32 - (self.left == MovementKey::Held) as i32;
        let u = (self.up == MovementKey::Held) as i32 - (self.down == MovementKey::Held) as i32;
        camera.position =
            camera.position + forward * (f as f32 * distance) + right * (r as f32 * distance);
        camera.position.y += u as f32 * distance;
    }
}
