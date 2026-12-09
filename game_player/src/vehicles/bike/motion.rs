//! Motorbike motion math (V1): accelerate, brake, steer, lean and wheel spin.
//!
//! Everything here is plain numbers so it can be tested without a world or a renderer.
//! Heading follows the project rule: forward = `(-sin yaw, 0, -cos yaw)` (AGENTS rule 5).

use glam::Vec3;

/// One frame of rider input. Same shape as the car's, so the car keys drive the bike too.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BikeInput {
    /// +1 forward, -1 back.
    pub throttle: f32,
    /// 0..1 brake.
    pub brake: f32,
    /// -1 left .. +1 right.
    pub steer: f32,
}

/// The moving part of a motorbike: where it is, which way it faces, how fast and how far it leans.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BikeMotion {
    pub position: Vec3,
    pub yaw: f32,
    /// Signed speed in m/s (+ forward).
    pub speed: f32,
    /// Smoothed handlebar, -1..1 (positive = right).
    pub steer: f32,
    /// Roll in radians, positive = leaning right.
    pub lean: f32,
    /// Wheel roll, radians (visual only).
    pub wheel_spin: f32,
}

impl BikeMotion {
    /// Flat unit heading on XZ.
    pub fn forward(&self) -> Vec3 {
        Vec3::new(-self.yaw.sin(), 0.0, -self.yaw.cos())
    }

    /// How fast it is going, always positive (km/h).
    pub fn speed_kmh(&self) -> f32 {
        self.speed.abs() * 3.6
    }
}

/// The numbers of `data/motorbike.json` the motion math needs, in metres and radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BikeMotionConfig {
    pub top_speed_mps: f32,
    pub reverse_speed_mps: f32,
    pub accel_mps2: f32,
    pub brake_mps2: f32,
    pub coast_mps2: f32,
    pub turn_rate_rad: f32,
    pub steer_rate: f32,
    pub lean_max_rad: f32,
    pub lean_rate: f32,
    pub lean_speed_ref: f32,
    pub wheel_radius: f32,
    pub crash_speed_kmh: f32,
}

/// What one motion step did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BikeMotionStep {
    pub moved_m: f32,
    pub speed_kmh: f32,
}

/// Advances the bike by `dt` seconds and puts it on the ground at `ground_y`.
pub fn step_motion(
    motion: &mut BikeMotion,
    input: &BikeInput,
    cfg: &BikeMotionConfig,
    ground_y: f32,
    dt: f32,
) -> BikeMotionStep {
    let dt = dt.clamp(0.0, 0.1);
    let throttle = input.throttle.clamp(-1.0, 1.0);
    let brake = input.brake.clamp(0.0, 1.0);
    let steer_in = input.steer.clamp(-1.0, 1.0);

    // The bars turn toward the input at a limited rate
    let steer_step = cfg.steer_rate * dt;
    motion.steer += (steer_in - motion.steer).clamp(-steer_step, steer_step);

    // Engine: quick off the line, slower near the top speed
    if throttle > 0.0 {
        let frac = (motion.speed / cfg.top_speed_mps.max(0.01)).clamp(0.0, 1.0);
        motion.speed += cfg.accel_mps2 * throttle * (1.0 - frac * 0.7) * dt;
    } else if throttle < 0.0 {
        if motion.speed > 0.1 {
            // S brakes while rolling forward
            motion.speed += cfg.brake_mps2 * throttle * dt;
        } else {
            // ... then backs up slowly
            motion.speed += cfg.accel_mps2 * 0.4 * throttle * dt;
        }
    }
    if brake > 0.0 {
        let drop = cfg.brake_mps2 * brake * dt;
        motion.speed = if motion.speed > 0.0 {
            (motion.speed - drop).max(0.0)
        } else {
            (motion.speed + drop).min(0.0)
        };
    }
    // Engine braking and rolling drag with no throttle
    if throttle.abs() < 0.05 && brake <= 0.0 {
        let drop = cfg.coast_mps2 * dt;
        motion.speed = if motion.speed > 0.0 {
            (motion.speed - drop).max(0.0)
        } else {
            (motion.speed + drop).min(0.0)
        };
    }
    motion.speed = motion
        .speed
        .clamp(-cfg.reverse_speed_mps, cfg.top_speed_mps);

    // Steering: no turn when stopped, a little less at top speed
    let speed_frac = (motion.speed.abs() / cfg.top_speed_mps.max(0.01)).clamp(0.0, 1.0);
    let grip = (motion.speed.abs() / 2.0).clamp(0.0, 1.0);
    let yaw_rate = cfg.turn_rate_rad * (1.0 - 0.45 * speed_frac);
    motion.yaw -= motion.steer * yaw_rate * grip * motion.speed.signum() * dt;

    // Lean into the corner; stand back up at a stop
    let lean_target = motion.steer
        * cfg.lean_max_rad
        * (motion.speed.abs() / cfg.lean_speed_ref.max(0.01)).clamp(0.0, 1.0)
        * motion.speed.signum();
    let lean_step = cfg.lean_rate * dt;
    motion.lean += (lean_target - motion.lean).clamp(-lean_step, lean_step);

    // Move along the heading and keep the wheels on the ground
    let before = motion.position;
    motion.position += motion.forward() * motion.speed * dt;
    motion.position.y = ground_y;
    motion.wheel_spin = (motion.wheel_spin + motion.speed * dt / cfg.wheel_radius.max(0.01))
        .rem_euclid(std::f32::consts::TAU);

    BikeMotionStep {
        moved_m: (motion.position - before).length(),
        speed_kmh: motion.speed_kmh(),
    }
}

/// True when a hit at this speed throws the rider off (`crashSpeedKmh` in `data/motorbike.json`).
pub fn crash_hard(speed_kmh: f32, cfg: &BikeMotionConfig) -> bool {
    speed_kmh.abs() > cfg.crash_speed_kmh
}

/// Damage the rider takes when thrown off at `speed_kmh`: none below the crash speed, then more.
pub fn fall_off_damage(speed_kmh: f32, cfg: &BikeMotionConfig) -> f32 {
    let over = (speed_kmh.abs() - cfg.crash_speed_kmh).max(0.0);
    if over <= 0.0 {
        0.0
    } else {
        (8.0 + over * 0.6).min(60.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> BikeMotionConfig {
        BikeMotionConfig {
            top_speed_mps: 145.0 / 3.6,
            reverse_speed_mps: 2.5,
            accel_mps2: 8.5,
            brake_mps2: 13.0,
            coast_mps2: 3.0,
            turn_rate_rad: 95.0f32.to_radians(),
            steer_rate: 4.0,
            lean_max_rad: 40.0f32.to_radians(),
            lean_rate: 150.0f32.to_radians(),
            lean_speed_ref: 18.0,
            wheel_radius: 0.33,
            crash_speed_kmh: 50.0,
        }
    }

    fn motion() -> BikeMotion {
        BikeMotion::default()
    }

    #[test]
    fn throttle_accelerates_and_caps_at_top_speed() {
        let cfg = cfg();
        let mut m = motion();
        let input = BikeInput {
            throttle: 1.0,
            brake: 0.0,
            steer: 0.0,
        };
        for _ in 0..2000 {
            step_motion(&mut m, &input, &cfg, 0.0, 1.0 / 60.0);
        }
        assert!(
            m.speed > cfg.top_speed_mps - 0.5,
            "near top speed: {}",
            m.speed
        );
        assert!(
            m.speed <= cfg.top_speed_mps + 0.001,
            "never over: {}",
            m.speed
        );
    }

    #[test]
    fn brake_stops_the_bike() {
        let cfg = cfg();
        let mut m = BikeMotion {
            speed: 20.0,
            ..motion()
        };
        let input = BikeInput {
            throttle: 0.0,
            brake: 1.0,
            steer: 0.0,
        };
        for _ in 0..600 {
            step_motion(&mut m, &input, &cfg, 0.0, 1.0 / 60.0);
        }
        assert_eq!(m.speed, 0.0);
    }

    #[test]
    fn steering_right_turns_right_and_leans_right() {
        let cfg = cfg();
        let mut m = BikeMotion {
            speed: 15.0,
            ..motion()
        };
        let input = BikeInput {
            throttle: 0.0,
            brake: 0.0,
            steer: 1.0,
        };
        for _ in 0..60 {
            step_motion(&mut m, &input, &cfg, 0.0, 1.0 / 60.0);
        }
        assert!(m.yaw < 0.0, "a right turn lowers yaw: {}", m.yaw);
        assert!(m.lean > 0.0, "leans into a right turn: {}", m.lean);
        assert!(
            m.lean <= cfg.lean_max_rad + 0.001,
            "never past the max: {}",
            m.lean
        );
    }

    #[test]
    fn no_turning_or_leaning_when_stopped() {
        let cfg = cfg();
        let mut m = motion();
        let input = BikeInput {
            throttle: 0.0,
            brake: 0.0,
            steer: 1.0,
        };
        for _ in 0..60 {
            step_motion(&mut m, &input, &cfg, 0.0, 1.0 / 60.0);
        }
        assert_eq!(m.yaw, 0.0);
        assert_eq!(m.lean, 0.0);
    }

    #[test]
    fn the_bike_follows_the_ground_height() {
        let cfg = cfg();
        let mut m = motion();
        step_motion(&mut m, &BikeInput::default(), &cfg, 7.5, 1.0 / 60.0);
        assert_eq!(m.position.y, 7.5);
    }

    #[test]
    fn crash_needs_the_crash_speed() {
        let cfg = cfg();
        assert!(!crash_hard(49.9, &cfg));
        assert!(crash_hard(50.1, &cfg));
        assert_eq!(fall_off_damage(40.0, &cfg), 0.0);
        assert!(fall_off_damage(80.0, &cfg) > fall_off_damage(55.0, &cfg));
    }

    #[test]
    fn forward_matches_the_heading_rule() {
        let m = BikeMotion {
            yaw: std::f32::consts::FRAC_PI_2,
            ..motion()
        };
        let f = m.forward();
        assert!((f.x + 1.0).abs() < 1e-5, "yaw 90 faces -X: {f:?}");
        assert!(f.z.abs() < 1e-5);
    }
}
