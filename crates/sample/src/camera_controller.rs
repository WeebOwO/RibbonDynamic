use glam::Vec3;
use raylib::prelude::*;

/// Mouse sensitivity in radians per pixel.
const SENSITIVITY: f32 = 0.0025;

pub fn to_raylib(v: Vec3) -> Vector3 {
    Vector3::new(v.x, v.y, v.z)
}

pub fn to_glam(v: Vector3) -> Vec3 {
    Vec3::new(v.x, v.y, v.z)
}

fn direction(yaw: f32, pitch: f32) -> Vec3 {
    Vec3::new(
        yaw.sin() * pitch.cos(),
        pitch.sin(),
        -yaw.cos() * pitch.cos(),
    )
}

/// Unity scene-view style fly controller:
/// RMB look, WASD move, Q/E down/up, Shift boost, wheel adjusts speed, MMB pan.
///
/// The camera itself is plain data; this type only turns input into updates for
/// its position and target.
pub struct CameraController {
    /// Yaw in radians; 0 looks down -Z.
    pub yaw: f32,
    /// Pitch in radians, clamped to +-~89 degrees.
    pub pitch: f32,
    /// Fly speed in world units per second.
    pub speed: f32,
    looking: bool,
}

impl CameraController {
    pub fn new(yaw: f32, pitch: f32) -> Self {
        Self {
            yaw,
            pitch,
            speed: 6.0,
            looking: false,
        }
    }

    pub fn forward(&self) -> Vec3 {
        direction(self.yaw, self.pitch)
    }

    /// Poll input and drive `camera` for this frame.
    pub fn update(&mut self, rl: &mut RaylibHandle, camera: &mut Camera3D, dt: f32) {
        // RMB: look around and capture the cursor.
        let wants_look = rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_RIGHT);
        if wants_look != self.looking {
            self.looking = wants_look;
            if wants_look {
                rl.disable_cursor();
            } else {
                rl.enable_cursor();
            }
        }

        if self.looking {
            let delta = rl.get_mouse_delta();
            self.yaw += delta.x * SENSITIVITY;
            self.pitch = (self.pitch - delta.y * SENSITIVITY).clamp(-1.55, 1.55);
        }

        let forward = self.forward();
        let right = forward.cross(Vec3::Y).normalize_or_zero();
        let mut position = to_glam(camera.position);

        // MMB: pan (Unity style).
        if rl.is_mouse_button_down(MouseButton::MOUSE_BUTTON_MIDDLE) {
            let delta = rl.get_mouse_delta();
            let pan = self.speed * 0.002;
            position += right * (-delta.x * pan) + Vec3::Y * (delta.y * pan);
        }

        // Wheel: adjust fly speed.
        let wheel = rl.get_mouse_wheel_move();
        if wheel != 0.0 {
            self.speed = (self.speed * 1.2f32.powf(wheel)).clamp(0.5, 200.0);
        }

        let mut dir = Vec3::ZERO;
        if rl.is_key_down(KeyboardKey::KEY_W) {
            dir += forward;
        }
        if rl.is_key_down(KeyboardKey::KEY_S) {
            dir -= forward;
        }
        if rl.is_key_down(KeyboardKey::KEY_D) {
            dir += right;
        }
        if rl.is_key_down(KeyboardKey::KEY_A) {
            dir -= right;
        }
        if rl.is_key_down(KeyboardKey::KEY_E) {
            dir += Vec3::Y;
        }
        if rl.is_key_down(KeyboardKey::KEY_Q) {
            dir -= Vec3::Y;
        }

        let boost = if rl.is_key_down(KeyboardKey::KEY_LEFT_SHIFT) {
            3.0
        } else {
            1.0
        };

        if dir.length_squared() > 0.0 {
            position += dir.normalize() * self.speed * boost * dt;
        }

        camera.position = to_raylib(position);
        camera.target = to_raylib(position + forward);
    }
}
