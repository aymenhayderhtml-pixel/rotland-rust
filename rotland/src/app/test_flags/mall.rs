//! `--mall[=inside|entrance]`: stand in the Ruined Mall, or in the street in front of it. The
//! mall's blocks are made solid around the spot first, so the floor comes from the mall colliders
//! and not from the ground above them.

use engine::Gpu;

use crate::app::state::{ActorsState, RenderState, SessionState, WorldState};
use crate::mall::MallSpot;

use super::tp::teleport_player_and_stream;

/// Teleports to the mall spot `key`.
pub(super) fn apply_mall_tp(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    session: &SessionState,
    key: &str,
) {
    let Some(spot) = MallSpot::parse(key) else {
        log::warn!("--mall={key}: expected inside|entrance");
        return;
    };
    let Some(pose) = world.mall.as_ref().and_then(|m| m.spot_pose(spot)) else {
        log::warn!("--mall={key}: this world has no mall");
        return;
    };
    teleport_player_and_stream(gpu, render, world, actors, session, pose.xz, pose.yaw);
    if let Some(probe) = pose.probe {
        let physics = &mut world.physics;
        if let Some(mall) = world.mall.as_mut() {
            mall.wait_built();
            mall.sync_solid(physics, probe);
        }
        let floor = world
            .mall
            .as_ref()
            .and_then(|m| m.floor_under(&world.physics, probe));
        match floor {
            Some(y) => set_height(render, actors, world, session, y),
            None => log::warn!("--mall={key}: no floor found under the spot"),
        }
    }
    render.flashlight_on = true;
}

/// Puts the player (and the camera) at height `y`, as `metro_tp` does for its custom heights.
fn set_height(
    render: &mut RenderState,
    actors: &mut ActorsState,
    world: &WorldState,
    session: &SessionState,
    y: f32,
) {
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
