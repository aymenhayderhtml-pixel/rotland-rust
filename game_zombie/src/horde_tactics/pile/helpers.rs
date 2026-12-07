//! Pure geometry and pile membership helpers for the wall pile-up tracker.

use std::collections::HashMap;

use glam::{Vec2, Vec3};

use super::super::tactics::to_camp_local;
use super::types::{PileMember, PileRole};

pub(super) fn is_pile_eligible(m: &PileMember) -> bool {
    !m.dead && !m.staggered && m.kind != "brute" && m.kind != "crawler"
}

pub(super) fn collect_base_ids<'a>(
    members: &'a [PileMember],
    roles: &HashMap<u64, PileRole>,
    camp_center: Vec3,
    camp_yaw: f32,
    wall_radius: f32,
    wall_band_m: f32,
) -> Vec<&'a PileMember> {
    members
        .iter()
        .filter(|m| {
            if m.dead || roles.contains_key(&m.id) {
                return false;
            }
            let local = to_camp_local(camp_center, camp_yaw, m.position);
            let outside = local.x.abs() >= wall_radius - 0.5 || local.y.abs() >= wall_radius - 0.5;
            let ring_dist = ring_dist_local(local, wall_radius);
            outside && ring_dist <= wall_band_m
        })
        .collect()
}

fn ring_dist_local(local: Vec2, radius: f32) -> f32 {
    let ax = local.x.abs();
    let az = local.y.abs();
    if ax < radius && az < radius {
        radius - ax.max(az)
    } else {
        Vec2::new((ax - radius).max(0.0), (az - radius).max(0.0)).length()
    }
}

pub(super) fn count_nearby_base(base: &[&PileMember], spot: Vec3, radius: f32) -> usize {
    base.iter().filter(|m| flat_dist(m.position, spot) <= radius).count()
}

pub(super) fn flat_dist(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

pub(super) fn move_flat_toward(from: Vec3, goal: Vec3, speed: f32, dt: f32) -> Vec3 {
    let d = Vec2::new(goal.x - from.x, goal.z - from.z);
    let len = d.length();
    let step = speed * dt;
    if len <= step || len < 1e-4 {
        Vec3::new(goal.x, from.y, goal.z)
    } else {
        let dir = d / len;
        Vec3::new(from.x + dir.x * step, from.y, from.z + dir.y * step)
    }
}

pub(super) fn face_toward(from: Vec3, to: Vec3) -> f32 {
    let dx = to.x - from.x;
    let dz = to.z - from.z;
    if dx * dx + dz * dz < 1e-6 {
        0.0
    } else {
        (-dx).atan2(-dz)
    }
}
