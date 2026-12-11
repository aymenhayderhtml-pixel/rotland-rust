//! Vine strips on ruin and house walls (V10 W7). Pure placement: rotland draws the strips
//! as instanced quads. A wall gets vines once its seeded hash is under the day's share.

use super::config::WorldAgingConfig;
use super::decay::{days_passed, pos_hash};

/// One wall spot that could carry vines: its base point (y is the ground under it) and yaw.
/// Yaw uses the Godot convention: forward = `(-sin yaw, 0, -cos yaw)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WallSpot {
    pub pos: [f32; 3],
    pub yaw: f32,
}

/// One vine strip to draw: its bottom centre, the wall yaw, and its size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VineStrip {
    pub pos: [f32; 3],
    pub yaw: f32,
    pub height_m: f32,
    pub width_m: f32,
}

/// Share of walls with vines on `day`. Never above `vine_max_share`.
pub fn vine_wall_share(cfg: &WorldAgingConfig, day: i32) -> f32 {
    (cfg.vine_per_day * days_passed(cfg, day)).clamp(0.0, cfg.vine_max_share)
}

/// Vine strips for the given wall spots on `day`. Each wall that is picked gets
/// `1..=vine_max_strips` strips spread along its face.
pub fn vine_strips(cfg: &WorldAgingConfig, day: i32, walls: &[WallSpot]) -> Vec<VineStrip> {
    let share = vine_wall_share(cfg, day);
    if share <= 0.0 || cfg.vine_max_strips == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for wall in walls {
        let (x, z) = (wall.pos[0], wall.pos[2]);
        if pos_hash(x, z, cfg.seed, 2) >= share {
            continue;
        }
        let count = 1 + (pos_hash(x, z, cfg.seed, 3) * cfg.vine_max_strips as f32) as u32;
        // Along the wall: the face runs at right angles to the forward vector.
        let (tan_x, tan_z) = (wall.yaw.cos(), -wall.yaw.sin());
        for k in 0..count.min(cfg.vine_max_strips) {
            let along = (pos_hash(x, z, cfg.seed, 4 + k) - 0.5) * cfg.vine_spread_m;
            out.push(VineStrip {
                pos: [x + tan_x * along, wall.pos[1], z + tan_z * along],
                yaw: wall.yaw,
                height_m: cfg.vine_height_m,
                width_m: cfg.vine_width_m,
            });
        }
    }
    out
}
