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
    let stand = match (thing.kind, ctx.world.world_gen.as_ref().and_then(|w| w.lake())) {
        ("boat", Some(lake)) => boat_stand(lake, thing.at, side),
        _ => thing.at + side * STAND_OFF,
    };
    // Godot yaw: forward = (-sin yaw, 0, -cos yaw), so the facing (dx, dz) gives yaw = atan2(-dx, -dz)
    let facing = -side;
    let yaw = (-facing.x).atan2(-facing.z);
    let reply = apply(ctx, DevAction::TeleportPose { pos: stand, yaw, y: None });
    if reply.starts_with("ERR") {
        return reply;
    }
    format!("OK goto {id}")
}

/// A spot next to a boat where the player may climb in: on land or on a dock, not in deep water.
/// Tries the side the player came from first, then turns around the boat.
fn boat_stand(lake: &world::LakeLayout, at: Vec3, side: Vec3) -> Vec3 {
    let turn = |deg: f32| {
        let r = deg.to_radians();
        glam::Vec3::new(side.x * r.cos() - side.z * r.sin(), 0.0, side.x * r.sin() + side.z * r.cos())
    };
    let angles = [0.0, 45.0, -45.0, 90.0, -90.0, 135.0, -135.0, 180.0];
    let spot = |deg: f32| at + turn(deg) * STAND_OFF;
    angles
        .iter()
        .map(|&deg| spot(deg))
        .find(|p| {
            let xz = glam::Vec2::new(p.x, p.z);
            lake.zone_at(xz) != world::LakeZone::Deep || game::swimming::is_on_dock(lake, xz)
        })
        .unwrap_or_else(|| spot(0.0))
}
