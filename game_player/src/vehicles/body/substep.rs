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

    /// Eases the steering angle toward the target, limited by the steering speed.
    fn update_steering(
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

    /// Casts all four wheel rays and fills in the suspension compression.
    fn cast_wheels(
        &mut self,
        cfg: &VehicleConfigData,
        physics: &PhysicsWorld,
        up: Vec3,
    ) -> ([f32; 4], [bool; 4], [Vec3; 4]) {
        // Pass 1: cast all four wheel rays (shared vertical lift so a hub pushed under
        // the ground on a hard landing still finds it)
        let mut raw_comp = [0.0f32; 4];
        let mut grounded_w = [false; 4];
        let mut hit_point = [Vec3::ZERO; 4];
        for (i, rest) in HUB_REST.iter().enumerate() {
            let hub = self.position + self.rotation * *rest;
            // godot: Vehicles/CarDrive.cs:96
            let max_dist = cfg.suspension_rest + cfg.suspension_travel + 0.1;
            // Cast from 1 m above the hub: a hub pushed under the ground on a hard landing or a slope
            // change must still find the ground (a ray starting inside it misses, and the car fell through)
            // new: DECISIONS 2026-12-07 (v2.0.1 audit: wheel ray start lift above the hub m)
            const LIFT: f32 = 1.0;
            let hit = physics.raycast_except(hub + up * LIFT, -up, max_dist + LIFT, self.self_tag).map(|mut h| {
                h.distance -= LIFT;
                h
            });

            let Some(hit) = hit else {
                self.compression[i] = 0.0;
                continue;
            };

            let dist = hit.distance;
            if dist > cfg.suspension_rest + cfg.suspension_travel {
                self.compression[i] = 0.0;
                continue;
            }

            self.grounded = true;
            grounded_w[i] = true;
            hit_point[i] = hit.point;
            // Godot CarDrive: the spring uses the full compression; only the reported value is clamped
            let compression = cfg.suspension_rest - dist;
            raw_comp[i] = compression;
            self.compression[i] = compression.clamp(-cfg.suspension_travel, cfg.suspension_travel);
        }
        (raw_comp, grounded_w, hit_point)
    }

    /// Anti-roll bars couple the left and right wheels of an axle; equal
    /// compression (flat ground) cancels out and keeps equilibrium exact.
    fn anti_roll_forces(&self, grounded_w: &[bool; 4], cfg: &VehicleConfigData) -> [f32; 4] {
        let body_cfg = &cfg.body;
        let front_arb = if grounded_w[0] && grounded_w[1] {
            (self.compression[0] - self.compression[1]) * body_cfg.anti_roll_stiffness
        } else {
            0.0
        };
        let rear_arb = if grounded_w[2] && grounded_w[3] {
            (self.compression[2] - self.compression[3]) * body_cfg.anti_roll_stiffness
        } else {
            0.0
        };
        [front_arb, -front_arb, rear_arb, -rear_arb]
    }

    /// Pass 2: suspension load, tires, drive and brakes, friction circle.
    fn apply_wheel_forces(&self, p: &WheelPass, net_force: &mut Vec3, net_torque: &mut Vec3) {
        for i in 0..4 {
            if !p.grounded_w[i] {
                continue;
            }
            let (wheel_force, torque) = self.wheel_step(i, p);
            *net_force += wheel_force;
            *net_torque += torque;
        }
    }

    /// Forces and torque from one grounded wheel.
    fn wheel_step(&self, i: usize, p: &WheelPass) -> (Vec3, Vec3) {
        let front = i <= 1;

        let steer_rot = if front {
            Quat::from_axis_angle(p.up, self.steer_angle)
        } else {
            Quat::IDENTITY
        };
        let wheel_forward = (steer_rot * p.fwd).normalize();
        let wheel_right = wheel_forward.cross(p.up).normalize();

        let offset = p.hit_point[i] - p.com_world;
        let point_velocity = self.linear_velocity + self.angular_velocity.cross(offset);
        let v_long = point_velocity.dot(wheel_forward);
        let v_lat = point_velocity.dot(wheel_right);

        let load = self.wheel_load(i, p, point_velocity);

        // Hill-hold: parked (or braking) on a slope, holds fore-aft and cross-slope without creeping
        // new: DECISIONS 2026-12-07 (v2.0.1 audit: parked hill-hold speed and throttle thresholds)
        let parked_hold = (!p.engine_on || p.controls.handbrake || p.controls.brake > 0.5)
            && v_long.abs() < 0.8
            && p.throttle.abs() < 0.05;

        let step = WheelStep {
            front,
            load,
            v_long,
            v_lat,
            wheel_forward,
            wheel_right,
            parked_hold,
            wheel_mass: p.wheel_mass,
            throttle: p.throttle,
            drive_total: p.drive_total,
            brake_total: p.brake_total,
            dt: p.dt,
            controls: p.controls,
            cfg: p.cfg,
        };

        let lateral = self.wheel_lateral(&step);
        let f_long = self.wheel_longitudinal(&step);

        // Combined friction circle: longitudinal and lateral share one grip budget
        let max_planar = p.cfg.grip_mu * load * p.cfg.body.friction_circle_scale;
        let planar_mag = f_long.hypot(lateral);
        let mut lateral = lateral;
        let mut f_long = f_long;
        if planar_mag > max_planar && planar_mag > 1e-4 {
            let scale = max_planar / planar_mag;
            f_long *= scale;
            lateral *= scale;
        }

        let wheel_force = p.up * load + wheel_right * lateral + wheel_forward * f_long;
        (wheel_force, offset.cross(wheel_force))
    }

    /// Spring, bump-stop, anti-roll and damping load on one wheel.
    fn wheel_load(&self, i: usize, p: &WheelPass, point_velocity: Vec3) -> f32 {
        // Progressive bump-stop: stiffer the deeper the suspension packs down (above 85% travel)
        // new: DECISIONS 2026-12-07 (v2.0.1 audit: progressive bump-stop threshold and stiffness multiplier)
        let bump_thresh = p.cfg.suspension_travel * 0.85;
        let bump_extra = (p.raw_comp[i] - bump_thresh).max(0.0) * p.cfg.spring_stiffness * 2.5;

        (p.cfg.spring_stiffness * p.raw_comp[i]
            + bump_extra
            + p.arb[i]
            - p.cfg.spring_damping * point_velocity.dot(p.up))
        .max(0.0)
    }

    /// Lateral tire force: cross-slope hold, slip-angle curve, or linear damping.
    fn wheel_lateral(&self, w: &WheelStep) -> f32 {
        let body_cfg = &w.cfg.body;
        let grip = if !w.front && w.controls.handbrake {
            w.cfg.handbrake_grip
        } else if !w.front {
            body_cfg.rear_grip
        } else {
            body_cfg.front_grip
        };
        let lat_max = w.cfg.grip_mu * w.load * grip;
        // new: DECISIONS 2026-12-07 (v2.0.1 audit: lateral slip-angle speed threshold m/s)
        if w.parked_hold && w.v_lat.abs() < 0.8 {
            let cross_slope_hold = w.wheel_mass * 9.8 * w.wheel_right.y;
            (-w.v_lat * w.wheel_mass * body_cfg.parked_hold_damping + cross_slope_hold)
                .clamp(-lat_max, lat_max)
        } else if w.v_long.abs() > 0.6 {
            let slip =
                (w.v_lat / w.v_long.abs().max(body_cfg.slip_min_speed)) * body_cfg.slip_stiffness;
            let raw_lat = -lat_max * (slip / (1.0 + slip.abs()));
            let no_flip = w.v_lat.abs() * w.wheel_mass / w.dt * body_cfg.lateral_no_flip_frac;
            raw_lat.clamp(-no_flip, no_flip)
        } else {
            (-w.v_lat * w.wheel_mass * body_cfg.low_speed_lateral_damping)
                .clamp(-lat_max, lat_max)
        }
    }

    /// Longitudinal tire force: drive (4WD split), hill-hold slope force, brake, rolling drag.
    fn wheel_longitudinal(&self, w: &WheelStep) -> f32 {
        let body_cfg = &w.cfg.body;
        // new: DECISIONS 2026-12-07 (v2.0.1 audit: 4WD front/rear drive torque split)
        let drive_share = if w.front { 0.225 } else { 0.275 };
        let mut f_long = w.drive_total * drive_share;
        // godot: Vehicles/CarDrive.cs:140
        let wheel_brake = w.brake_total * 0.25;
        if w.parked_hold {
            let slope_hold = w.wheel_mass * 9.8 * w.wheel_forward.y;
            let creep_damp = -w.v_long * w.wheel_mass * body_cfg.parked_hold_damping;
            let hold_cap = w.cfg.grip_mu * w.load;
            f_long = (slope_hold + creep_damp).clamp(-hold_cap, hold_cap);
        // godot: Vehicles/CarDrive.cs:141
        } else if wheel_brake > 0.0 && w.v_long.abs() > 0.01 {
            let cap = w.v_long.abs() * w.wheel_mass / w.dt * body_cfg.brake_cap_frac;
            f_long += -w.v_long.signum() * wheel_brake.min(cap);
        // new: DECISIONS 2026-12-07 (v2.0.1 audit: coasting rolling resistance N)
        } else if w.throttle.abs() < 0.05 && w.v_long.abs() > 0.05 {
            f_long += -w.v_long.signum() * 55.0;
        }
        f_long
    }

    /// Aerodynamic drag, linear and angular integration.
    fn integrate_motion(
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

/// Drive and brake totals from the throttle, speed and slope.
fn drive_and_brake(
    controls: &CarControls,
    cfg: &VehicleConfigData,
    throttle: f32,
    speed_kmh: f32,
    forward_speed: f32,
    fwd: Vec3,
) -> (f32, f32) {
    let mut drive_total = 0.0f32;
    let mut brake_total = cfg.brake_force * controls.brake.clamp(0.0, 1.0);

    // godot: Vehicles/CarDrive.cs:61
    if throttle > 0.0 && forward_speed < -0.5 {
        brake_total = brake_total.max(cfg.brake_force * throttle);
    } else if throttle > 0.0 {
        drive_total =
            cfg.engine_force * throttle * (1.0 - speed_kmh / cfg.top_speed_kmh).clamp(0.0, 1.0);
    // godot: Vehicles/CarDrive.cs:69
    } else if throttle < 0.0 && forward_speed > 0.5 {
        brake_total = brake_total.max(cfg.brake_force * -throttle);
    } else if throttle < 0.0 {
        drive_total = -cfg.reverse_force
            * -throttle
            * (1.0 - speed_kmh / cfg.reverse_top_kmh).clamp(0.0, 1.0);
    }

    // 4WD low range: extra crawl torque when pulling uphill below 40 km/h
    // new: DECISIONS 2026-12-07 (v2.0.1 audit: 4WD uphill crawl torque boost)
    if drive_total > 0.0 && fwd.y > 0.04 && speed_kmh < 40.0 {
        drive_total *= 1.0 + (fwd.y * 1.6).clamp(0.0, 0.35);
    }

    if controls.handbrake {
        brake_total = brake_total.max(cfg.brake_force * 0.5);
    }

    (drive_total, brake_total)
}
