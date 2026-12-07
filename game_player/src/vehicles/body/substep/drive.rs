//! Drive and brake force totals from throttle, speed and slope.

use super::*;

/// Drive and brake totals from the throttle, speed and slope.
pub(super) fn drive_and_brake(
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
