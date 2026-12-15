//! The stop spot must not be inside a solid (a wall, rock or car): rays from chest and head height start inside it.

use glam::Vec3;

use super::Ctx;
use crate::sweep::thresholds;

/// Chest and head height above the ground, in metres.
const BODY_HEIGHTS_M: [f32; 2] = [0.9, 1.6];

pub fn check(ctx: &Ctx) -> Vec<String> {
    let Some(player) = ctx.actors.player_ctrl.as_ref() else { return Vec::new() };
    let at = player.position;
    let ground = ctx.world.height(at.x, at.z);
    let mut lines = Vec::new();
    for h in BODY_HEIGHTS_M {
        let origin = Vec3::new(at.x, ground + h, at.z);
        let hit = ctx.world.physics.raycast(origin, Vec3::X, thresholds::INSIDE_RAY_M * 2.0);
        if thresholds::inside_solid(hit.map(|x| x.distance)) {
            lines.push(format!("stop spot inside a solid at {:.1},{:.1} (height {h:.1} m)", at.x, at.z));
            break;
        }
    }
    lines
}
