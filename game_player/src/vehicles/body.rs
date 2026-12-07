use glam::{Quat, Vec3};
use physics::PhysicsWorld;

use crate::vehicles::config::VehicleConfigData;
use crate::vehicles::controls::CarControls;

mod obstacles;
mod substep;
#[cfg(test)]
mod tests;

/// Hub rest positions in car local space (FL, FR, RL, RR), matching VEHICLE_CONTRACT.md and CarModel.cs.
// new: DECISIONS 2026-12-07 (v2.0.1 audit: wheel hub rest offsets from VEHICLE_CONTRACT.md track/wheelbase and Car.cs WheelRadius)
pub const HUB_REST: [Vec3; 4] = [
    Vec3::new(-0.78, 0.30, -1.26), // FL
    Vec3::new(0.78, 0.30, -1.26),  // FR
    Vec3::new(-0.78, 0.30, 1.26),  // RL
    Vec3::new(0.78, 0.30, 1.26),   // RR
];

/// Rigid body physics simulation for the car (port of CarDrive.cs and RigidBody3D setup).
#[derive(Clone, Debug, PartialEq)]
pub struct CarBody {
    pub position: Vec3,
    pub rotation: Quat,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub compression: [f32; 4],
    pub steer_angle: f32,
    pub grounded: bool,
    /// The physics tag of this car's own parked box (see `car_tag`), skipped by its rays.
    pub self_tag: u128,
    /// Fastest impact speed (m/s) this frame's obstacle sweep detected (reset every update).
    pub last_impact_speed: f32,
}

impl Default for CarBody {
    fn default() -> Self {
        Self::new(Vec3::ZERO, Quat::IDENTITY)
    }
}

impl CarBody {
    pub fn new(position: Vec3, rotation: Quat) -> Self {
        Self {
            position,
            rotation,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            compression: [0.0; 4],
            steer_angle: 0.0,
            grounded: false,
            self_tag: 0,
            last_impact_speed: 0.0,
        }
    }

    pub fn forward_speed(&self) -> f32 {
        let fwd = self.rotation * -Vec3::Z;
        self.linear_velocity.dot(fwd)
    }

    pub fn speed_kmh(&self) -> f32 {
        // godot: Vehicles/CarDrive.cs:49
        self.forward_speed().abs() * 3.6
    }

    /// True when the vehicle is rolled past ~75 degrees or upside-down.
    pub fn is_flipped(&self) -> bool {
        (self.rotation * Vec3::Y).y < 0.25
    }

    /// Rights an overturned vehicle in place while preserving its forward heading.
    pub fn recover_flip(&mut self) {
        let mut fwd = self.rotation * -Vec3::Z;
        fwd.y = 0.0;
        let yaw = if fwd.length_squared() > 1e-4 {
            let f = fwd.normalize();
            (-f.x).atan2(-f.z)
        } else {
            0.0
        };
        // new: DECISIONS 2026-12-07 (v2.0.1 audit: flip recovery vertical lift m)
        self.position.y += 0.65;
        self.rotation = Quat::from_rotation_y(yaw);
        self.linear_velocity = Vec3::ZERO;
        self.angular_velocity = Vec3::ZERO;
    }

    /// Advances the body physics by dt, breaking into 1/60s sub-steps.
    pub fn update(
        &mut self,
        dt: f32,
        controls: &CarControls,
        engine_on: bool,
        cfg: &VehicleConfigData,
        physics: &PhysicsWorld,
    ) {
        self.last_impact_speed = 0.0;
        // new: DECISIONS 2026-12-07 (v2.0.1 audit: 60 Hz vehicle physics substep)
        let sub_dt = 1.0 / 60.0;
        let mut remaining = dt;
        while remaining > 0.0001 {
            let step = remaining.min(sub_dt);
            self.substep(step, controls, engine_on, cfg, physics);
            remaining -= step;
        }
    }
}
