//! Rowing on a river stretch (R50-08). Same speeds and turning as the lake rowing boat (`motion.rs`,
//! not changed); the stops are the river's banks, its shallow water and the two ends of the stretch.

use glam::Vec2;

use super::config::BoatConfig;
use super::motion::{Boat, BoatControls, StepEvent};

/// Forward direction on XZ for a yaw (AGENTS rule 7: forward = (-sin yaw, -cos yaw)).
fn forward_of(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}

/// True when the whole hull (centre, four corners) stands on river water inside the stretch.
/// `water(p)` is the surface height where the water is deep enough, None elsewhere.
pub fn river_hull_fits(
    pos: Vec2,
    yaw: f32,
    water: &dyn Fn(Vec2) -> Option<f32>,
    in_stretch: &dyn Fn(Vec2) -> bool,
    cfg: &BoatConfig,
) -> bool {
    let fwd = forward_of(yaw);
    let right = Vec2::new(-fwd.y, fwd.x);
    let hw = cfg.hull_half_width_m;
    let hl = cfg.hull_half_length_m;
    let points = [
        pos,
        pos + fwd * hl + right * hw,
        pos + fwd * hl - right * hw,
        pos - fwd * hl + right * hw,
        pos - fwd * hl - right * hw,
    ];
    points.iter().all(|p| in_stretch(*p) && water(*p).is_some())
}

/// Moves the river boat one step. Each axis is tested on its own, so a boat blocked on one side keeps
/// sliding on the other. A turn that would put the hull on the bank is undone. Any block sets speed 0.
pub fn river_step(
    boat: &mut Boat,
    controls: BoatControls,
    dt: f32,
    water: &dyn Fn(Vec2) -> Option<f32>,
    in_stretch: &dyn Fn(Vec2) -> bool,
    cfg: &BoatConfig,
) -> StepEvent {
    let target = if controls.row >= 0.0 {
        // data: boats.json cruiseSpeedMps (same rowing speed as the lake)
        cfg.cruise_speed_mps * controls.row.min(1.0)
    } else {
        // data: boats.json reverseSpeedMps
        cfg.reverse_speed_mps * controls.row.max(-1.0)
    };
    let rate = if target.abs() > boat.speed.abs() {
        // data: boats.json accelMps2
        cfg.accel_mps2
    } else {
        // data: boats.json brakeMps2
        cfg.brake_mps2
    };
    let step = rate * dt;
    boat.speed = if (target - boat.speed).abs() <= step {
        target
    } else {
        boat.speed + step * (target - boat.speed).signum()
    };

    let old_yaw = boat.yaw;
    // data: boats.json turnRateDegPerSec
    boat.yaw += controls.turn.clamp(-1.0, 1.0) * cfg.turn_rate_deg_per_sec.to_radians() * dt;
    if !river_hull_fits(boat.pos, boat.yaw, water, in_stretch, cfg) {
        boat.yaw = old_yaw;
    }

    let delta = forward_of(boat.yaw) * boat.speed * dt;
    let mut event = StepEvent::Moved;
    let try_x = Vec2::new(boat.pos.x + delta.x, boat.pos.y);
    if river_hull_fits(try_x, boat.yaw, water, in_stretch, cfg) {
        boat.pos.x = try_x.x;
    } else {
        event = StepEvent::BlockedShore;
    }
    let try_z = Vec2::new(boat.pos.x, boat.pos.y + delta.y);
    if river_hull_fits(try_z, boat.yaw, water, in_stretch, cfg) {
        boat.pos.y = try_z.y;
    } else {
        event = StepEvent::BlockedShore;
    }

    if event != StepEvent::Moved {
        boat.speed = 0.0;
    }
    event
}
