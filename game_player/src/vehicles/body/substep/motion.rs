//! Steering easing and motion integration for one sub-step.

use super::*;

impl CarBody {
    /// Eases the steering angle toward the target, limited by the steering speed.
    pub(super) fn update_steering(
        &mut self,
        dt: f32,
        controls: &CarControls,
        engine_on: bool,
        cfg: &VehicleConfigData,
        speed_kmh: f32,
    ) {
        let steer_target = if engine_on {
            -controls.steer
                * cfg.max_steer_rad
                // godot: Vehicles/CarDrive.cs:49
                * (1.0 - 0.4 * (speed_kmh / cfg.top_speed_kmh).clamp(0.0, 1.0))
        } else {
            0.0
        };
        let max_steer_step = cfg.steer_speed_rad * dt;
        let diff = steer_target - self.steer_angle;
        if diff.abs() <= max_steer_step {
            self.steer_angle = steer_target;
        } else {
            self.steer_angle += diff.signum() * max_steer_step;
        }
    }

    /// Aerodynamic drag, linear and angular integration.
    pub(super) fn integrate_motion(
        &mut self,
        dt: f32,
        net_force: Vec3,
        net_torque: Vec3,
        cfg: &VehicleConfigData,
    ) {
        let body_cfg = &cfg.body;
        // Aerodynamic drag (quadratic in speed)
        let speed = self.linear_velocity.length();
        let net_force = net_force - self.linear_velocity * speed * body_cfg.aero_drag;

        let lin_acc = net_force / cfg.mass;
        self.linear_velocity += lin_acc * dt;
        // new: DECISIONS 2026-12-07 (v2.0.1 audit: linear velocity damping)
        self.linear_velocity *= (1.0 - 0.02 * dt).max(0.0);
        self.position += self.linear_velocity * dt;

        // Box inertia (w, h, d from vehicles.json body block)
        let (w, h, d) = (
            body_cfg.inertia_width,
            body_cfg.inertia_height,
            body_cfg.inertia_depth,
        );
        // new: DECISIONS 2026-12-07 (v2.0.1 audit: rectangular prism inertia divisor 12)
        let ix = (cfg.mass / 12.0) * (h * h + d * d);
        let iy = (cfg.mass / 12.0) * (w * w + d * d);
        let iz = (cfg.mass / 12.0) * (w * w + h * h);
        let inv_inertia = Vec3::new(1.0 / ix, 1.0 / iy, 1.0 / iz);

        let local_torque = self.rotation.inverse() * net_torque;
        let local_ang_acc = local_torque * inv_inertia;
        let ang_acc = self.rotation * local_ang_acc;
        self.angular_velocity += ang_acc * dt;
        let ang_damp = if self.grounded {
            body_cfg.angular_damping_grounded
        } else {
            body_cfg.angular_damping_airborne
        };
        self.angular_velocity *= (1.0 - ang_damp * dt).max(0.0);

        let ang_speed = self.angular_velocity.length();
        if ang_speed > 1e-6 {
            let axis = self.angular_velocity / ang_speed;
            let angle = ang_speed * dt;
            self.rotation = (Quat::from_axis_angle(axis, angle) * self.rotation).normalize();
        }
    }
}
