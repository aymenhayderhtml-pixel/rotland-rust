//! Rowing boat motion on the lake: speed, turning and the shore and dock stops.

use glam::Vec2;
use world::LakeLayout;

use super::config::BoatConfig;

/// One rowing boat. `pos` is on the XZ plane.
#[derive(Clone, Debug, PartialEq)]
pub struct Boat {
    pub id: String,
    pub pos: Vec2,
    pub yaw: f32,
    pub speed: f32,
}

impl Boat {
    /// Forward direction on XZ (AGENTS rule 7: yaw forward = (-sin yaw, -cos yaw)).
    pub fn forward(&self) -> Vec2 {
        Vec2::new(-self.yaw.sin(), -self.yaw.cos())
    }
}

/// Player rowing input, each -1..1. `row` +1 rows forward, -1 backs up.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BoatControls {
    pub row: f32,
    pub turn: f32,
}

/// What one step did, for the game loop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepEvent {
    Moved,
    BlockedShore,
    BlockedDock,
}

/// Height of the boat model origin: the hull centre sits on the waterline (R49-03), so this is the
/// lake surface. The keel then hangs under the surface and the gunwale stands above it.
pub fn float_y(lake: &LakeLayout) -> f32 {
    lake.water_level
}

/// Moves `value` toward `target` by at most `step`.
fn move_toward(value: f32, target: f32, step: f32) -> f32 {
    if (target - value).abs() <= step {
        target
    } else {
        value + step * (target - value).signum()
    }
}

/// Half width of the dock block zone for a hull: the dock half width, the same edge pad as
/// `swimming::is_on_dock` and the hull half width.
fn dock_block_half_width(lake: &LakeLayout, cfg: &BoatConfig) -> f32 {
    // new: DECISIONS 2026-11-23 (same edge pad as swimming::is_on_dock)
    let edge_pad = 0.5;
    lake.config.docks.width * 0.5 + edge_pad + cfg.hull_half_width_m
}

/// Distance from the dock centre line to a boat spot beside the dock: just outside the block zone.
pub fn dock_spot_side_m(lake: &LakeLayout, cfg: &BoatConfig) -> f32 {
    dock_block_half_width(lake, cfg) + cfg.dock_spot_clearance_m
}

/// True when the hull centred on `p` overlaps a dock footprint.
/// Same footprint as `swimming::is_on_dock`, grown by the hull half width (sides)
/// and the hull half length (ends).
pub fn hull_hits_dock(lake: &LakeLayout, p: Vec2, cfg: &BoatConfig) -> bool {
    // new: DECISIONS 2026-11-23 (same end pad as swimming::is_on_dock)
    let end_pad = 1.0;
    let half_w = dock_block_half_width(lake, cfg);
    let end_grow = end_pad + cfg.hull_half_length_m;
    for dock in &lake.docks {
        let dir = dock.forward();
        let perp = Vec2::new(-dir.y, dir.x);
        let to_p = p - dock.start;
        let along = to_p.dot(dir);
        let across = to_p.dot(perp).abs();
        if along >= -end_grow && along <= dock.length() + end_grow && across <= half_w {
            return true;
        }
    }
    false
}

/// A point the hull may not move onto: too shallow water, or a dock.
fn blocked(lake: &LakeLayout, p: Vec2, cfg: &BoatConfig) -> Option<StepEvent> {
    if hull_hits_dock(lake, p, cfg) {
        Some(StepEvent::BlockedDock)
    } else if lake.depth_at(p) < cfg.min_water_depth_m {
        Some(StepEvent::BlockedShore)
    } else {
        None
    }
}

/// Advances the boat by `dt` seconds. Each axis is tested on its own, so a
/// boat blocked on one side keeps moving on the other. Any block sets speed 0.
pub fn step(
    boat: &mut Boat,
    controls: BoatControls,
    dt: f32,
    lake: &LakeLayout,
    cfg: &BoatConfig,
) -> StepEvent {
    let target = if controls.row >= 0.0 {
        cfg.cruise_speed_mps * controls.row.min(1.0)
    } else {
        cfg.reverse_speed_mps * controls.row.max(-1.0)
    };
    let rate = if target.abs() > boat.speed.abs() {
        cfg.accel_mps2
    } else {
        cfg.brake_mps2
    };
    boat.speed = move_toward(boat.speed, target, rate * dt);
    boat.yaw += controls.turn.clamp(-1.0, 1.0) * cfg.turn_rate_deg_per_sec.to_radians() * dt;

    let fwd = boat.forward();
    let delta = fwd * boat.speed * dt;
    let mut event = StepEvent::Moved;

    let try_x = Vec2::new(boat.pos.x + delta.x, boat.pos.y);
    match blocked(lake, try_x, cfg) {
        Some(e) => {
            event = e;
        }
        None => boat.pos.x = try_x.x,
    }
    let try_z = Vec2::new(boat.pos.x, boat.pos.y + delta.y);
    match blocked(lake, try_z, cfg) {
        Some(e) => {
            if event == StepEvent::Moved || e == StepEvent::BlockedDock {
                event = e;
            }
        }
        None => boat.pos.y = try_z.y,
    }

    if event != StepEvent::Moved {
        boat.speed = 0.0;
    }
    event
}
