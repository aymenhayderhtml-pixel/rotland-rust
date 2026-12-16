//! `face <id>`: turns the player and the camera to a thing from `near`, in place (no move).

use glam::Vec3;

use super::cmd_near::things;
use super::commands::Ctx;

/// Height of the aimed point on the thing (m): the chest.
const CHEST_HEIGHT: f32 = 1.0;
/// Standing eye height (m) when there is no camera rig.
const STANDING_EYE: f32 = 1.65;
/// Steepest tilt `face` gives the camera (rad, about 80 degrees).
const MAX_PITCH: f32 = 1.4;

/// Turns the player and the camera toward `id` without moving, and tilts the camera to its chest, so
/// the crosshair is on it. `ERR` when no loaded thing has that id.
pub fn face(ctx: &mut Ctx, id: &str) -> String {
    let Some(thing) = things(ctx).into_iter().find(|t| t.id == id) else {
        return format!("ERR no {id} (list them: near 200)");
    };
    let p = ctx.actors.player;
    let dir = Vec3::new(thing.at.x - p.x, 0.0, thing.at.z - p.z);
    if dir.length_squared() < 1e-4 {
        return format!("ERR {id} is on top of the player");
    }
    let target = thing.at + Vec3::Y * CHEST_HEIGHT;
    // The camera looks past the shoulder: its ray starts at the pivot (eye height) moved right by the shoulder
    // offset, so the yaw is solved from that point (a few steps, the offset turns with the yaw).
    let (base, shoulder) = match ctx.actors.camera_rig.as_ref() {
        Some(rig) => (p + Vec3::Y * rig.eye_height, rig.shoulder_offset.x),
        None => (p + Vec3::Y * STANDING_EYE, 0.0),
    };
    let mut yaw = yaw_towards(target - base);
    for _ in 0..3 {
        let (sy, cy) = yaw.sin_cos();
        let beside = base + Vec3::new(cy, 0.0, -sy) * shoulder;
        yaw = yaw_towards(target - beside);
    }
    let (sy, cy) = yaw.sin_cos();
    let beside = base + Vec3::new(cy, 0.0, -sy) * shoulder;
    if let Some(p) = ctx.actors.player_ctrl.as_mut() {
        p.yaw = yaw;
    }
    if let Some(rig) = ctx.actors.camera_rig.as_mut() {
        rig.yaw = yaw;
        // Tilt so the crosshair lands on the chest.
        let to = target - beside;
        rig.pitch = to.y.atan2(Vec3::new(to.x, 0.0, to.z).length()).clamp(-MAX_PITCH, MAX_PITCH);
    }
    format!("OK face {id}")
}

/// Godot yaw that faces the horizontal direction of `d`: forward = (-sin yaw, 0, -cos yaw).
fn yaw_towards(d: Vec3) -> f32 {
    (-d.x).atan2(-d.z)
}
