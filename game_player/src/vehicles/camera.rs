use glam::{Quat, Vec2, Vec3};
use physics::PhysicsWorld;

mod view;

pub const MIN_DISTANCE: f32 = 1.5;
pub const ORBIT_MOUSE_RAD_PER_PIXEL: f32 = 0.004;

/// Camera mode while driving: chase camera, tight trail view, or hood-mounted view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CarCameraMode {
    #[default]
    Chase,
    Close,
    Hood,
}

impl CarCameraMode {
    pub fn next(self) -> Self {
        match self {
            Self::Chase => Self::Close,
            Self::Close => Self::Hood,
            Self::Hood => Self::Chase,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Chase => "CHASE",
            Self::Close => "CLOSE",
            Self::Hood => "HOOD",
        }
    }
}

/// Solved camera pose produced by `CarCamera::step_drive`.
#[derive(Clone, Copy, Debug)]
pub struct CarCameraOutput {
    pub eye: Vec3,
    pub target: Vec3,
    pub fov_y_deg: f32,
}

/// Driver camera follow math (port of scripts/Vehicles/CarCamera.cs).
#[derive(Clone, Debug)]
pub struct CarCamera {
    mode: CarCameraMode,
    active: bool,
    snap: bool,
    yaw_offset: f32,
    pitch: f32,
    idle_orbit_timer: f32,
    current_eye: Vec3,
    current_target: Vec3,
    current_fov: f32,
    shake: f32,
    shake_phase: f32,
    /// Riding a motorbike: a closer chase view (ISSUES 011).
    bike: bool,
}

impl Default for CarCamera {
    fn default() -> Self {
        Self::new()
    }
}

impl CarCamera {
    pub fn new() -> Self {
        Self {
            mode: CarCameraMode::Chase,
            active: false,
            snap: true,
            yaw_offset: 0.0,
            pitch: 0.22,
            idle_orbit_timer: 0.0,
            current_eye: Vec3::ZERO,
            current_target: Vec3::ZERO,
            current_fov: 75.0,
            shake: 0.0,
            shake_phase: 0.0,
            bike: false,
        }
    }

    pub fn mode(&self) -> CarCameraMode {
        self.mode
    }

    pub fn is_hood(&self) -> bool {
        self.mode == CarCameraMode::Hood
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn activate(&mut self) {
        self.active = true;
        self.snap = true;
        self.yaw_offset = 0.0;
        self.pitch = 0.22;
        self.idle_orbit_timer = 0.0;
        self.current_fov = 75.0;
    }

    pub fn deactivate(&mut self) {
        self.active = false;
        self.shake = 0.0;
    }

    pub fn cycle_mode(&mut self) -> CarCameraMode {
        self.mode = self.mode.next();
        self.snap = true;
        self.yaw_offset = 0.0;
        self.mode
    }

    pub fn orbit(&mut self, relative_pixels: Vec2) {
        if relative_pixels.length_squared() <= 1e-4 {
            return;
        }
        self.yaw_offset -= relative_pixels.x * ORBIT_MOUSE_RAD_PER_PIXEL;
        self.idle_orbit_timer = 0.0;
        if self.is_hood() {
            self.pitch = (self.pitch + relative_pixels.y * ORBIT_MOUSE_RAD_PER_PIXEL).clamp(-0.25, 0.30);
            self.yaw_offset = self.yaw_offset.clamp(-0.95, 0.95);
        } else {
            self.pitch = (self.pitch + relative_pixels.y * ORBIT_MOUSE_RAD_PER_PIXEL).clamp(-0.10, 0.85);
        }
    }

    /// Turns the camera around the car by `yaw` radians (test screenshots, `--car-yaw`).
    pub fn set_orbit_yaw(&mut self, yaw: f32) {
        self.yaw_offset = yaw;
        self.idle_orbit_timer = 0.0;
        self.snap = true;
    }

    /// Motorbike (closer chase view) or car.
    pub fn set_bike(&mut self, bike: bool) {
        self.bike = bike;
    }

    pub fn add_shake(&mut self, amount: f32) {
        self.shake = (self.shake + amount.max(0.0)).min(1.0);
    }

    /// Advances the camera position for this frame.
    #[allow(clippy::too_many_arguments)]
    pub fn step_drive(
        &mut self,
        dt: f32,
        car_pos: Vec3,
        car_rot: Quat,
        speed_kmh: f32,
        car_tag: u128,
        physics: &PhysicsWorld,
    ) -> CarCameraOutput {
        self.idle_orbit_timer += dt;
        self.shake = (self.shake - dt * 2.8).max(0.0);
        self.shake_phase += dt * 42.0;

        // Re-center behind the car once the driver has stopped orbiting and is moving
        if self.idle_orbit_timer > 1.2 && speed_kmh > 4.0 {
            self.yaw_offset *= (-2.8f32 * dt).exp();
        }

        let speed_frac = (speed_kmh / 90.0).clamp(0.0, 1.0);

        let (desired_eye, desired_look, target_fov) =
            self.desired_view(car_pos, car_rot, speed_frac, car_tag, physics);

        self.ease_view(desired_eye, desired_look, target_fov, dt);

        let (eye, target) = self.shaken_pose();

        CarCameraOutput {
            eye,
            target,
            fov_y_deg: self.current_fov,
        }
    }

    /// Eases (or snaps) eye, look target and FOV toward the desired pose.
    fn ease_view(&mut self, desired_eye: Vec3, desired_look: Vec3, target_fov: f32, dt: f32) {
        // Hood snaps immediately; everything else eases in smoothly
        if self.is_hood() || self.snap {
            self.current_eye = desired_eye;
            self.current_target = desired_look;
        } else {
            let eye_w = 1.0 - (-10.0 * dt).exp();
            let target_w = 1.0 - (-14.0 * dt).exp();
            self.current_eye = self.current_eye.lerp(desired_eye, eye_w);
            self.current_target = self.current_target.lerp(desired_look, target_w);
        }

        // FOV eases toward target (snap during re-activate/cycle)
        if self.snap {
            self.current_fov = target_fov;
        } else {
            let fov_w = 1.0 - (-6.0 * dt).exp();
            self.current_fov += (target_fov - self.current_fov) * fov_w;
        }
        self.snap = false;
    }

    /// Impact shake decaying with time (adds on top, never permanent).
    fn shaken_pose(&self) -> (Vec3, Vec3) {
        let mut eye = self.current_eye;
        let mut target = self.current_target;
        if self.shake > 0.001 {
            let mag = self.shake * self.shake * 0.22;
            let off = Vec3::new(
                self.shake_phase.sin(),
                (self.shake_phase * 1.37).cos() * 0.7,
                (self.shake_phase * 0.83).sin() * 0.5,
            ) * mag;
            eye += off;
            target += off * 0.4;
        }
        (eye, target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat_world() -> PhysicsWorld {
        let mut world = PhysicsWorld::new();
        let heights = vec![0.0f32; physics::CHUNK_SAMPLES * physics::CHUNK_SAMPLES];
        for cz in -2..=2 {
            for cx in -2..=2 {
                world.add_ground_chunk(glam::IVec2::new(cx, cz), &heights);
            }
        }
        world
    }

    #[test]
    fn cycle_mode_loops_chase_close_hood() {
        let mut cam = CarCamera::new();
        assert_eq!(cam.mode(), CarCameraMode::Chase);
        assert_eq!(cam.cycle_mode(), CarCameraMode::Close);
        assert_eq!(cam.cycle_mode(), CarCameraMode::Hood);
        assert_eq!(cam.cycle_mode(), CarCameraMode::Chase);
        assert_eq!(cam.mode().label(), "CHASE");
        assert_eq!(CarCameraMode::Close.label(), "CLOSE");
        assert_eq!(CarCameraMode::Hood.label(), "HOOD");
    }

    #[test]
    fn chase_cam_increases_fov_with_speed_and_avoids_ground() {
        let world = flat_world();
        let mut slow = CarCamera::new();
        slow.activate();
        let eye_slow = slow.step_drive(0.016, Vec3::ZERO, Quat::IDENTITY, 0.0, 0, &world);
        let mut fast = CarCamera::new();
        fast.activate();
        let eye_fast = fast.step_drive(0.016, Vec3::ZERO, Quat::IDENTITY, 80.0, 0, &world);
        assert!(
            eye_fast.fov_y_deg > eye_slow.fov_y_deg,
            "FOV widens with speed: {:.1} vs {:.1}",
            eye_fast.fov_y_deg,
            eye_slow.fov_y_deg
        );
        assert!(
            eye_fast.eye.y >= 0.9,
            "eye stays at least 0.9 m above the ground, is {:.2}",
            eye_fast.eye.y
        );
    }

    #[test]
    fn shake_decays_to_zero() {
        let world = flat_world();
        let mut cam = CarCamera::new();
        cam.activate();
        cam.add_shake(1.0);
        for _ in 0..120 {
            cam.step_drive(1.0 / 60.0, Vec3::ZERO, Quat::IDENTITY, 0.0, 0, &world);
        }
        assert!(
            cam.shake <= 0.001,
            "shake should decay toward zero, is {:.4}",
            cam.shake
        );
    }
}
