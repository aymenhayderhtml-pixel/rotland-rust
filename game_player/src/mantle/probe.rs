//! Ray probes for [`find_mantle`]: wall face, ledge top, standing room and landing.

use glam::Vec3;
use physics::PhysicsWorld;

use super::config::MantleConfig;

// Probe geometry in metres. // new: DECISIONS 2026-12-09
const TOP_RAY_STEP: f32 = 0.1;
const TOP_RAY_EXTRA: f32 = 0.6;
const CLEARANCE_START_LIFT: f32 = 0.02;
const LANDING_RAY_PAD: f32 = 0.05;
const MIN_FORWARD_LEN_SQ: f32 = 0.5;

/// Scripted pull-up path computed by [`find_mantle`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MantlePlan {
    /// Feet position when the mantle starts.
    pub start: Vec3,
    /// Highest point of the path, just above the ledge edge.
    pub top: Vec3,
    /// Where the feet end up, standing on the ledge.
    pub land: Vec3,
    /// Height of the ledge top above the start.
    pub ledge_y: f32,
    /// How long the pull-up takes.
    pub seconds: f32,
}

/// Pure probe: returns a plan when a ledge `minLedgeHeight..=maxLedgeHeight`
/// above `feet` is straight ahead along `forward` (unit, flat) and can be stood on.
pub fn find_mantle(
    physics: &PhysicsWorld,
    feet: Vec3,
    forward: Vec3,
    cfg: &MantleConfig,
) -> Option<MantlePlan> {
    let fwd = Vec3::new(forward.x, 0.0, forward.z).normalize_or_zero(); // new: DECISIONS 2026-12-09
    if fwd.length_squared() < MIN_FORWARD_LEN_SQ {
        return None;
    }

    let d = probe_face(physics, feet, fwd, cfg)?;
    let (ledge_y, top_y) = probe_top(physics, feet, fwd, d, cfg)?;
    let land = probe_landing(physics, feet, fwd, d, top_y, cfg)?;

    let top = Vec3::new(
        feet.x + fwd.x * (d + TOP_RAY_STEP),
        top_y + cfg.top_lift,
        feet.z + fwd.z * (d + TOP_RAY_STEP),
    );

    Some(MantlePlan {
        start: feet,
        top,
        land,
        ledge_y,
        seconds: cfg.pull_up_seconds,
    })
}

/// Step 1: a forward ray finds the wall face in front of the chest.
fn probe_face(physics: &PhysicsWorld, feet: Vec3, fwd: Vec3, cfg: &MantleConfig) -> Option<f32> {
    let origin = feet + Vec3::Y * cfg.face_ray_height;
    let hit = physics.raycast(origin, fwd, cfg.probe_distance)?;
    Some(hit.distance)
}

/// Step 2: a down ray finds the ledge top; its height above the feet must be
/// inside the configured range. Returns `(height above feet, top y)`.
fn probe_top(
    physics: &PhysicsWorld,
    feet: Vec3,
    fwd: Vec3,
    d: f32,
    cfg: &MantleConfig,
) -> Option<(f32, f32)> {
    let origin_y = feet.y + cfg.max_ledge_height + cfg.top_ray_margin;
    let origin = Vec3::new(
        feet.x + fwd.x * (d + TOP_RAY_STEP),
        origin_y,
        feet.z + fwd.z * (d + TOP_RAY_STEP),
    );
    let hit = physics.raycast(
        origin,
        Vec3::NEG_Y,
        cfg.max_ledge_height + cfg.top_ray_margin + TOP_RAY_EXTRA,
    )?;
    let h = hit.point.y - feet.y;
    if h < cfg.min_ledge_height || h > cfg.max_ledge_height {
        return None;
    }
    Some((h, hit.point.y))
}

/// Step 3: the top must be deep enough to stand on and have head room above.
/// Also checks the head room over the edge during the pull-up.
fn probe_landing(
    physics: &PhysicsWorld,
    feet: Vec3,
    fwd: Vec3,
    d: f32,
    top_y: f32,
    cfg: &MantleConfig,
) -> Option<Vec3> {
    let stand_dist = d + cfg.stand_depth;
    let stand_origin = Vec3::new(
        feet.x + fwd.x * stand_dist,
        top_y + cfg.top_ray_margin,
        feet.z + fwd.z * stand_dist,
    );
    let stand_ray_len = cfg.top_ray_margin + cfg.top_tolerance + LANDING_RAY_PAD;
    let stand_hit = physics.raycast(stand_origin, Vec3::NEG_Y, stand_ray_len)?;
    if (stand_hit.point.y - top_y).abs() > cfg.top_tolerance {
        return None;
    }

    let land = Vec3::new(
        feet.x + fwd.x * (d + cfg.landing_forward),
        top_y,
        feet.z + fwd.z * (d + cfg.landing_forward),
    );
    let edge = Vec3::new(
        feet.x + fwd.x * (d + TOP_RAY_STEP),
        top_y + CLEARANCE_START_LIFT,
        feet.z + fwd.z * (d + TOP_RAY_STEP),
    );
    let land_clear = land + Vec3::Y * CLEARANCE_START_LIFT;
    for origin in [edge, land_clear] {
        if physics
            .raycast(origin, Vec3::Y, cfg.clearance_above)
            .is_some()
        {
            return None;
        }
    }
    Some(land)
}
