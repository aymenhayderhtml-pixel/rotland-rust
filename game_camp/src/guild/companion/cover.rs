//! Cover-point selection for companions using physics raycasts or explicit cover candidates (S7).

use glam::{Vec2, Vec3};
use physics::PhysicsWorld;

const COVER_DIRECTIONS: usize = 8;
const EYE_HEIGHT: f32 = 1.2; // new: DECISIONS 2026-12-06 (companion chest/eye raycast height)
const MIN_COVER_DIST: f32 = 1.2; // new: DECISIONS 2026-12-06

/// Finds a nearby cover position that blocks line-of-sight to `threat_pos`.
/// Checks explicit `cover_candidates` first, then probes around `member_pos` against `physics`.
pub fn find_cover_point(
    member_pos: Vec3,
    threat_pos: Vec3,
    search_radius: f32,
    safe_offset: f32,
    cover_candidates: &[Vec3],
    physics: Option<&PhysicsWorld>,
) -> Option<Vec3> {
    let mut best: Option<(Vec3, f32)> = None;
    let max_sq = search_radius * search_radius;

    // 1. Check explicit cover candidates (e.g. walls, cars, buildings passed by caller).
    for &cand in cover_candidates {
        let d_sq = xz_dist_sq(member_pos, cand);
        if d_sq > max_sq {
            continue;
        }
        if has_cover_from(cand, threat_pos, physics)
            && best.is_none_or(|(_, best_sq)| d_sq < best_sq)
        {
            best = Some((cand, d_sq));
        }
    }
    if let Some((pt, _)) = best {
        return Some(pt);
    }

    // 2. Probe 8 radial directions against static physics colliders to duck behind nearby walls/cars.
    let phys = physics?;
    let eye = member_pos + Vec3::Y * EYE_HEIGHT;
    for i in 0..COVER_DIRECTIONS {
        let angle = (i as f32) * std::f32::consts::TAU / (COVER_DIRECTIONS as f32);
        let dir = Vec3::new(angle.cos(), 0.0, angle.sin());
        if let Some(hit) = phys.raycast(eye, dir, search_radius)
            && hit.distance >= MIN_COVER_DIST
        {
            // Stand on the side of the obstacle opposite the threat.
            let away_from_threat = Vec2::new(
                hit.point.x - threat_pos.x,
                hit.point.z - threat_pos.z,
            );
            let away = away_from_threat.try_normalize().unwrap_or(Vec2::new(dir.x, dir.z));
            let spot = Vec3::new(
                hit.point.x + away.x * safe_offset,
                member_pos.y,
                hit.point.z + away.y * safe_offset,
            );
            if has_cover_from(spot, threat_pos, Some(phys)) {
                let d_sq = xz_dist_sq(member_pos, spot);
                if best.is_none_or(|(_, best_sq)| d_sq < best_sq) {
                    best = Some((spot, d_sq));
                }
            }
        }
    }
    best.map(|(pt, _)| pt)
}

/// Returns true when static geometry blocks line-of-sight between `spot` and `threat_pos`.
pub fn has_cover_from(spot: Vec3, threat_pos: Vec3, physics: Option<&PhysicsWorld>) -> bool {
    let Some(phys) = physics else {
        return false;
    };
    let origin = spot + Vec3::Y * EYE_HEIGHT;
    let target = threat_pos + Vec3::Y * EYE_HEIGHT;
    let delta = target - origin;
    let dist = delta.length();
    if dist <= 0.2 {
        return false;
    }
    phys.raycast(origin, delta / dist, dist - 0.1).is_some()
}

fn xz_dist_sq(a: Vec3, b: Vec3) -> f32 {
    let dx = a.x - b.x;
    let dz = a.z - b.z;
    dx * dx + dz * dz
}
