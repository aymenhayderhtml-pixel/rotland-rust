//! `--mine=entrance|hall` (and the scene key `mine`): stand at the mine entrance, or on the level 1
//! hall floor with the flashlight on. Inside the mine the floor comes from the cave colliders, not
//! from the mountain top above them.

use engine::Gpu;
use glam::Vec3;

use crate::app::state::{ActorsState, RenderState, SessionState, WorldState};
use crate::mine::MineSpot;

use super::tp::teleport_player_and_stream;

/// Teleports to the mine spot `key`. For the hall, the cave colliders around the spot are made
/// solid first, then the player is set on the floor under the spot.
pub(super) fn apply_mine_tp(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    session: &SessionState,
    key: &str,
) {
    let Some(spot) = MineSpot::parse(key) else {
        log::warn!("--mine={key}: expected entrance|hall|drift");
        return;
    };
    let Some(pose) = render.mine.as_ref().and_then(|m| m.spot_pose(spot)) else {
        log::warn!("--mine={key}: this world has no mine");
        return;
    };
    teleport_player_and_stream(gpu, render, world, actors, session, pose.xz, pose.yaw);
    let floor_y = match pose.probe {
        Some(probe) => floor_at_probe(render, world, probe),
        None => None,
    };
    match floor_y {
        Some(y) => set_height(render, actors, world, session, y),
        None if pose.probe.is_some() => log::warn!("--mine={key}: no floor found under the spot"),
        None => {}
    }
    if matches!(spot, MineSpot::Hall | MineSpot::Drift) {
        render.flashlight_on = true;
    }
}

/// Waits for the mine, makes the colliders near `probe` solid, and returns the floor under it.
fn floor_at_probe(render: &mut RenderState, world: &mut WorldState, probe: Vec3) -> Option<f32> {
    let mine = render.mine.as_mut()?;
    mine.wait_built();
    mine.sync_solid(&mut world.physics, probe);
    render.mine.as_ref()?.floor_under(&world.physics, probe)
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
