//! `--bunker[=inside|hatch]`: stand in the Sector 4 Bunker hall with the flashlight on, or on the
//! ground in front of its hatch. Inside, the floor comes from the bunker colliders.

use engine::Gpu;
use glam::Vec3;

use crate::app::state::{ActorsState, RenderState, SessionState, WorldState};
use crate::bunker::BunkerSpot;

use super::tp::teleport_player_and_stream;

/// Teleports to the bunker spot `key`. For the hall, the bunker colliders around the spot are made
/// solid first, then the player is set on the floor under the spot.
pub(super) fn apply_bunker_tp(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    session: &SessionState,
    key: &str,
) {
    let Some(spot) = BunkerSpot::parse(key) else {
        log::warn!("--bunker={key}: expected inside|hatch");
        return;
    };
    let Some(pose) = world.bunker.as_ref().and_then(|b| b.spot_pose(spot)) else {
        log::warn!("--bunker={key}: this world has no bunker");
        return;
    };
    teleport_player_and_stream(gpu, render, world, actors, session, pose.xz, pose.yaw);
    let floor_y = match pose.probe {
        Some(probe) => floor_at_probe(world, probe),
        None => None,
    };
    match floor_y {
        Some(y) => set_height(render, actors, world, session, y),
        None if pose.probe.is_some() => log::warn!("--bunker={key}: no floor found under the spot"),
        None => {}
    }
    if matches!(spot, BunkerSpot::Hall) {
        render.flashlight_on = true;
    }
}

/// Makes the colliders near `probe` solid and returns the floor under it.
fn floor_at_probe(world: &mut WorldState, probe: Vec3) -> Option<f32> {
    let bunker = world.bunker.as_mut()?;
    bunker.sync_solid(&mut world.physics, probe);
    world.bunker.as_ref()?.floor_under(&world.physics, probe)
}

/// Puts the player (and the camera) at height `y`, as `metro_tp` does for its custom heights.
fn set_height(render: &mut RenderState, actors: &mut ActorsState, world: &WorldState, session: &SessionState, y: f32) {
    actors.player.y = y;
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position.y = y;
    }
    if let Some(rig) = actors.camera_rig.as_mut()
        && session.scene == "play"
        && !session.free_cam
    {
        render.camera = rig.camera(&actors.player, &world.physics);
    }
}
