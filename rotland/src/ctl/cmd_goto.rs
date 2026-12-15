//! `goto <id>`: teleports the player next to a thing from `near`, facing it.

use glam::Vec3;

use super::cmd_near::things;
use super::cmd_world::apply;
use super::commands::Ctx;
use crate::dev_panel::actions::DevAction;

/// How far the player stands from the thing (m), on the side they came from.
const STAND_OFF: f32 = 1.5;

/// Teleports next to `id`, facing it. `ERR` when no loaded thing has that id.
pub fn goto(ctx: &mut Ctx, id: &str) -> String {
    let Some(thing) = things(ctx).into_iter().find(|t| t.id == id) else {
        return format!("ERR no {id} (list them: near 200)");
    };
    let player = ctx.actors.player;
    let mut side = Vec3::new(player.x - thing.at.x, 0.0, player.z - thing.at.z);
    if side.length_squared() < 1e-4 {
        side = Vec3::Z;
    }
    let side = side.normalize();
    let stand = thing.at + side * STAND_OFF;
    // Godot yaw: forward = (-sin yaw, 0, -cos yaw), so the facing (dx, dz) gives yaw = atan2(-dx, -dz)
    let facing = -side;
    let yaw = (-facing.x).atan2(-facing.z);
    let reply = apply(ctx, DevAction::TeleportPose { pos: stand, yaw, y: None });
    if reply.starts_with("ERR") {
        return reply;
    }
    format!("OK goto {id}")
}
