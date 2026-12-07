//! Nearest blocking base part in front of an attacker.

use glam::{Vec2, Vec3};

use super::super::def::BuildConfig;
use super::super::state::BaseState;

/// Minimum horizontal cosine between zombie->part and zombie->player for a part to count as blocking.
const MIN_FORWARD_DOT: f32 = 0.25; // new: DECISIONS 2026-11-23
/// Squared horizontal distance threshold below which direction is treated as degenerate.
const DIR_EPSILON_SQ: f32 = 1e-6; // new: DECISIONS 2026-11-23

/// Finds the nearest blocking part within `reach` that lies roughly between the attacker and player.
pub(super) fn find_target_part(
    base: &BaseState,
    build: &BuildConfig,
    attacker_pos: Vec3,
    player: Vec3,
    reach: f32,
) -> Option<u32> {
    if reach <= 0.0 {
        return None;
    }

    let to_player_xz = Vec2::new(player.x - attacker_pos.x, player.z - attacker_pos.z);
    let player_dist_sq = to_player_xz.length_squared();
    if player_dist_sq <= DIR_EPSILON_SQ {
        return None;
    }
    let player_dist = player_dist_sq.sqrt();
    let dir_to_player = to_player_xz / player_dist;
    let reach_sq = reach * reach;

    let mut best: Option<(u32, f32)> = None;

    for part in &base.parts {
        if part.door_open {
            continue;
        }

        let to_part_xz = Vec2::new(
            part.position.x - attacker_pos.x,
            part.position.z - attacker_pos.z,
        );
        let horiz_sq = to_part_xz.length_squared();
        if horiz_sq > reach_sq {
            continue;
        }

        if horiz_sq > DIR_EPSILON_SQ {
            let proj = to_part_xz.dot(dir_to_player);
            if proj <= 0.0 || proj > player_dist {
                continue;
            }
            let horiz_dist = horiz_sq.sqrt();
            if proj / horiz_dist < MIN_FORWARD_DOT {
                continue;
            }
        }

        let Some(def) = build.get(&part.part) else {
            continue;
        };
        let min_y = part.position.y;
        let max_y = part.position.y + def.height.max(0.0);
        let dy = if attacker_pos.y < min_y {
            min_y - attacker_pos.y
        } else if attacker_pos.y > max_y {
            attacker_pos.y - max_y
        } else {
            0.0
        };
        let dist_sq = horiz_sq + dy * dy;
        if dist_sq > reach_sq {
            continue;
        }

        if !base.blocks_zombies(build, part.id) {
            continue;
        }

        let is_better = match best {
            None => true,
            Some((best_id, best_dist_sq)) => {
                dist_sq < best_dist_sq || (dist_sq == best_dist_sq && part.id < best_id)
            }
        };
        if is_better {
            best = Some((part.id, dist_sq));
        }
    }

    best.map(|(id, _)| id)
}
