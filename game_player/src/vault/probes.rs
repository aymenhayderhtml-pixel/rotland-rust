//! Ray probes for [`super::find_vault`]: front face, top surface, far edge and landing.

use super::*;

/// Steps 1-2: the low ray finds the front face, the high ray must miss.
pub(super) fn probe_face(
    physics: &PhysicsWorld,
    feet: Vec3,
    fwd: Vec3,
    cfg: &VaultConfig,
) -> Option<f32> {
    let low_origin = feet + Vec3::Y * LOW_RAY_HEIGHT;
    let face_hit = physics.raycast(low_origin, fwd, cfg.probe_distance)?;
    let d = face_hit.distance;

    let high_origin = feet + Vec3::Y * (cfg.max_height + HIGH_RAY_MARGIN);
    if physics
        .raycast(high_origin, fwd, d + HIGH_RAY_EXTRA)
        .is_some()
    {
        return None;
    }
    Some(d)
}

/// Steps 3-4: the down ray finds the top surface; the clearance ray above it must miss.
/// Returns `(height above feet, top y)`.
pub(super) fn probe_top(
    physics: &PhysicsWorld,
    feet: Vec3,
    fwd: Vec3,
    d: f32,
    cfg: &VaultConfig,
) -> Option<(f32, f32)> {
    let top_ray_y = feet.y + cfg.max_height + TOP_RAY_HEIGHT_MARGIN;
    let top_origin = Vec3::new(
        feet.x + fwd.x * (d + TOP_RAY_STEP),
        top_ray_y,
        feet.z + fwd.z * (d + TOP_RAY_STEP),
    );
    let top_hit = physics.raycast(
        top_origin,
        Vec3::NEG_Y,
        cfg.max_height + TOP_RAY_HEIGHT_MARGIN + HIGH_RAY_EXTRA,
    )?;
    let h = top_hit.point.y - feet.y;
    if h < cfg.min_height || h > cfg.max_height {
        return None;
    }
    let top_y = top_hit.point.y;

    let clearance_origin = top_hit.point + Vec3::Y * CLEARANCE_START_LIFT;
    if physics
        .raycast(clearance_origin, Vec3::Y, cfg.clearance_above)
        .is_some()
    {
        return None;
    }
    Some((h, top_y))
}

/// Step 5: walk forward in small steps to find the far edge within `max_thickness`.
pub(super) fn probe_far_edge(
    physics: &PhysicsWorld,
    feet: Vec3,
    fwd: Vec3,
    d: f32,
    top_y: f32,
    h: f32,
    cfg: &VaultConfig,
) -> Option<f32> {
    let mut far_edge_dist = None;
    let mut offset = TOP_RAY_STEP;
    let thickness_ray_len = h + cfg.max_landing_drop + HIGH_RAY_EXTRA;
    while offset <= cfg.max_thickness + STEP_EPSILON {
        let probe_dist = d + offset;
        let probe_origin = Vec3::new(
            feet.x + fwd.x * probe_dist,
            top_y + TOP_RAY_HEIGHT_MARGIN,
            feet.z + fwd.z * probe_dist,
        );
        let dropped = match physics.raycast(probe_origin, Vec3::NEG_Y, thickness_ray_len) {
            Some(hit) => hit.point.y < top_y - FAR_EDGE_DROP,
            None => true,
        };
        if dropped {
            far_edge_dist = Some(probe_dist);
            break;
        }
        offset += TOP_RAY_STEP;
    }
    far_edge_dist
}

/// Step 6: the landing ray past the far edge must hit valid ground.
pub(super) fn probe_landing(
    physics: &PhysicsWorld,
    feet: Vec3,
    fwd: Vec3,
    far_edge_dist: f32,
    top_y: f32,
    cfg: &VaultConfig,
) -> Option<Vec3> {
    let land_dist = far_edge_dist + cfg.landing_distance;
    let land_origin = Vec3::new(
        feet.x + fwd.x * land_dist,
        top_y + TOP_RAY_HEIGHT_MARGIN,
        feet.z + fwd.z * land_dist,
    );
    let land_ray_len = (top_y - feet.y) + cfg.max_landing_drop + HIGH_RAY_EXTRA;
    let land_hit = physics.raycast(land_origin, Vec3::NEG_Y, land_ray_len)?;
    if top_y - land_hit.point.y < FAR_EDGE_DROP || feet.y - land_hit.point.y > cfg.max_landing_drop
    {
        return None;
    }
    Some(land_hit.point)
}
