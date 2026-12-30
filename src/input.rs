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
        ] {
            if *key == MovementKey::Held {
                *key = MovementKey::AwaitRelease;
            }
        }
        self.take_mouse_delta();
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

    pub fn take_mouse_delta(&mut self) -> (f32, f32) {
        let delta = (self.mouse_dx, self.mouse_dy);

        self.mouse_dx = 0.0;
        self.mouse_dy = 0.0;

        delta
    }
}
