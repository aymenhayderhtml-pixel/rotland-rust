//! Desired eye, look target and FOV for each driving camera mode.

use glam::{Quat, Vec3};
use physics::PhysicsWorld;

use super::{CarCamera, CarCameraMode, MIN_DISTANCE};

impl CarCamera {
    /// Desired `(eye, look target, fov)` for the current mode at `speed_frac`.
    pub(super) fn desired_view(
        &self,
        car_pos: Vec3,
        car_rot: Quat,
        speed_frac: f32,
        car_tag: u128,
        physics: &PhysicsWorld,
    ) -> (Vec3, Vec3, f32) {
        match self.mode {
            CarCameraMode::Hood => self.hood_view(car_pos, car_rot, speed_frac),
            CarCameraMode::Chase | CarCameraMode::Close => {
                self.chase_view(car_pos, car_rot, speed_frac, car_tag, physics)
            }
        }
    }

    fn hood_view(&self, car_pos: Vec3, car_rot: Quat, speed_frac: f32) -> (Vec3, Vec3, f32) {
        // The glass-tint windshield is opaque (ends z = -0.77): mount the
        // camera on the cowl at z = -0.86, looking over the hood and bullbar
        let eye_local = Vec3::new(-0.28, 1.24, -0.86);
        let desired_eye = car_pos + car_rot * eye_local;
        let look_local = Quat::from_rotation_y(self.yaw_offset.clamp(-0.95, 0.95))
            * Quat::from_rotation_x(-self.pitch.clamp(-0.25, 0.30))
            * Vec3::NEG_Z;
        let desired_look = desired_eye + (car_rot * look_local) * 10.0;
        let target_fov = 75.0 + speed_frac * 5.0;
        (desired_eye, desired_look, target_fov)
    }

    fn chase_view(
        &self,
        car_pos: Vec3,
        car_rot: Quat,
        speed_frac: f32,
        car_tag: u128,
        physics: &PhysicsWorld,
    ) -> (Vec3, Vec3, f32) {
        let (base_dist, pivot_h) = match (self.mode, self.bike) {
            (CarCameraMode::Chase, false) => (6.2 + speed_frac * 0.9, 1.50),
            (CarCameraMode::Close, false) => (4.3 + speed_frac * 0.5, 1.38),
            // new: DECISIONS 2026-12-15 (ISSUES 011: owner said the motorbike camera was too far)
            (CarCameraMode::Chase, true) => (3.4 + speed_frac * 0.6, 1.45),
            (CarCameraMode::Close, true) => (2.6 + speed_frac * 0.3, 1.40),
            (CarCameraMode::Hood, _) => unreachable!(),
        };
        let pivot = car_pos + Vec3::Y * pivot_h;
        let mut flat_back = car_rot * Vec3::Z;
        flat_back.y = 0.0;
        let flat_back = if flat_back.length_squared() < 1e-6 {
            Vec3::Z
        } else {
            flat_back.normalize()
        };
        let yawed = Quat::from_axis_angle(Vec3::Y, self.yaw_offset) * flat_back;
        let dir = yawed * self.pitch.cos() + Vec3::Y * self.pitch.sin();

        // Wall avoidance: pull the eye in when something is behind the car
        let mut dist = base_dist;
        if let Some(hit) = physics.raycast_except(pivot, dir, base_dist, car_tag) {
            dist = (hit.distance - 0.35).max(MIN_DISTANCE);
        }
        let mut desired_eye = pivot + dir * dist;
        // Ground clearance: stay at least 0.9 m above the hillside
        if let Some(h) = physics.ground_height(desired_eye.x, desired_eye.z) {
            desired_eye.y = desired_eye.y.max(h + 0.9);
        }
        let desired_look = pivot + (car_rot * Vec3::NEG_Z) * (1.2 + speed_frac * 1.5);
        let target_fov = 75.0 + speed_frac * 9.0;
        (desired_eye, desired_look, target_fov)
    }
}
