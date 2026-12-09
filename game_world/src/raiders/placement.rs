//! Where raider groups appear: road checkpoints picked along the road polylines by
//! seed, and occasional roaming bands around the player. Pure placement, no physics.

use std::f32::consts::TAU;

use glam::Vec3;
use world::Road;

use super::config::RaiderConfig;
use super::rng::RaiderRng;

/// One road checkpoint: a stable key (same spot every time) and where it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CheckpointSpot {
    pub key: u64,
    pub position: Vec3,
    /// Facing along the road.
    pub yaw: f32,
}

/// SplitMix64 finalizer: a stable hash for checkpoint keys and rolls.
fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// A number in `[0, 1)` from four mixed inputs.
fn roll(seed: u64, a: u64, b: u64, c: u64) -> f32 {
    (mix(seed ^ mix(a ^ mix(b ^ mix(c)))) >> 40) as f32 / (1u64 << 24) as f32
}

/// Every checkpoint near `player` that the seed gives a group. The same seed and
/// player place the same spots, so a group is always the same band.
pub fn checkpoint_spots(
    roads: &[Road],
    seed: u64,
    player: Vec3,
    cfg: &RaiderConfig,
    ground: &dyn Fn(f32, f32) -> Option<f32>,
) -> Vec<CheckpointSpot> {
    let mut spots = Vec::new();
    if cfg.checkpoint_spacing_m <= 0.0 {
        return spots;
    }
    for (road_index, road) in roads.iter().enumerate() {
        if road.points.len() < 2 {
            continue;
        }
        let mut travelled = 0.0_f32;
        let mut next_at = cfg.checkpoint_spacing_m * 0.5;
        let mut step_index = 0_u64;
        for pair in road.points.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let seg = b - a;
            let len = seg.length();
            if len < 0.01 {
                continue;
            }
            while next_at <= travelled + len {
                let t = (next_at - travelled) / len;
                let p = a + seg * t;
                // Distance first: only nearby checkpoints ask the ground for a height.
                let (dx, dz) = (p.x - player.x, p.y - player.z);
                let dist_sq = dx * dx + dz * dz;
                let near = dist_sq <= cfg.spawn_radius_m * cfg.spawn_radius_m
                    && dist_sq >= cfg.min_spawn_distance_m * cfg.min_spawn_distance_m;
                if near && roll(seed, road_index as u64, step_index, 0x5EED) < cfg.checkpoint_chance
                {
                    let pos = Vec3::new(p.x, ground(p.x, p.y).unwrap_or(0.0), p.y);
                    // Forward along the road: (-sin yaw, -cos yaw) = direction.
                    let yaw = (-seg.x).atan2(-seg.y);
                    spots.push(CheckpointSpot {
                        key: mix(seed
                            ^ 0x9E37_79B9_7F4A_7C15
                            ^ (road_index as u64).rotate_left(32)
                            ^ step_index),
                        position: pos,
                        yaw,
                    });
                }
                step_index += 1;
                next_at += cfg.checkpoint_spacing_m;
            }
            travelled += len;
        }
    }
    spots
}

/// A random point 45..85 m around the player on loaded ground, for a roaming band.
pub fn roam_spot(
    player: Vec3,
    rng: &mut RaiderRng,
    cfg: &RaiderConfig,
    ground: &dyn Fn(f32, f32) -> Option<f32>,
) -> Option<Vec3> {
    for _ in 0..8 {
        let angle = rng.range_f32(0.0, TAU);
        let dist = rng.range_f32(cfg.roam_min_m, cfg.roam_max_m.max(cfg.roam_min_m));
        let x = player.x + angle.cos() * dist;
        let z = player.z + angle.sin() * dist;
        if let Some(y) = ground(x, z) {
            return Some(Vec3::new(x, y, z));
        }
    }
    None
}
