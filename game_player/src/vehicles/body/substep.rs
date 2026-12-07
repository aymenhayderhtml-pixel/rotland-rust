use super::*;

/// Values shared by every wheel in the force pass of a sub-step.
struct WheelPass<'a> {
    up: Vec3,
    fwd: Vec3,
    com_world: Vec3,
    wheel_mass: f32,
    throttle: f32,
    drive_total: f32,
    brake_total: f32,
    engine_on: bool,
    dt: f32,
    controls: &'a CarControls,
    cfg: &'a VehicleConfigData,
    grounded_w: [bool; 4],
    raw_comp: [f32; 4],
    arb: [f32; 4],
    hit_point: [Vec3; 4],
}

/// Per-wheel values shared by the lateral and longitudinal force helpers.
struct WheelStep<'a> {
    front: bool,
    load: f32,
    v_long: f32,
    v_lat: f32,
    wheel_forward: Vec3,
    wheel_right: Vec3,
    parked_hold: bool,
    wheel_mass: f32,
    throttle: f32,
    drive_total: f32,
    brake_total: f32,
    dt: f32,
    controls: &'a CarControls,
    cfg: &'a VehicleConfigData,
}

impl CarBody {
    /// Single sub-step of physics integration matching CarDrive.cs.
    pub(super) fn substep(
        &mut self,
        dt: f32,
        controls: &CarControls,
        engine_on: bool,
        cfg: &VehicleConfigData,
        physics: &PhysicsWorld,
    ) {
        let fwd = self.rotation * -Vec3::Z;
        let up = self.rotation * Vec3::Y;
        let forward_speed = self.linear_velocity.dot(fwd);
        // godot: Vehicles/CarDrive.cs:49
        let speed_kmh = forward_speed.abs() * 3.6;

        self.update_steering(dt, controls, engine_on, cfg, speed_kmh);

        let throttle = if engine_on {
            controls.throttle.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let (drive_total, brake_total) =
            drive_and_brake(controls, cfg, throttle, speed_kmh, forward_speed, fwd);

        // godot: Vehicles/Car.cs:89
        let com_local = Vec3::new(0.0, 0.3, 0.0);
        let com_world = self.position + self.rotation * com_local;

        // new: DECISIONS 2026-12-07 (v2.0.1 audit: gravity acceleration m/s^2)
        let mut net_force = Vec3::new(0.0, -cfg.mass * 9.8, 0.0);
        let mut net_torque = Vec3::ZERO;

        self.grounded = false;
        let wheel_mass = cfg.mass / 4.0;

        let (raw_comp, grounded_w, hit_point) = self.cast_wheels(cfg, physics, up);
        let arb = self.anti_roll_forces(&grounded_w, cfg);

        let pass = WheelPass {
            up,
            fwd,
            com_world,
            wheel_mass,
            throttle,
            drive_total,
            brake_total,
            engine_on,
            dt,
            controls,
            cfg,
            grounded_w,
            raw_comp,
            arb,
            hit_point,
        };
        self.apply_wheel_forces(&pass, &mut net_force, &mut net_torque);

        self.integrate_motion(dt, net_force, net_torque, cfg);
        self.pushout_obstacles(com_world, physics);
    }
}

mod drive;
mod motion;
mod wheel;

use drive::drive_and_brake;
