//! `--hospital[=inside|entrance]`: stand in the hospital, or in the street in front of it. The
//! hospital's blocks are made solid around the spot first, so the floor comes from the hospital
//! colliders and not from the ground above them.

use engine::Gpu;

use crate::app::state::{ActorsState, RenderState, SessionState, WorldState};
use crate::hospital::HospitalSpot;

use super::tp::teleport_player_and_stream;

/// Teleports to the hospital spot `key`.
pub(super) fn apply_hospital_tp(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    session: &SessionState,
    key: &str,
) {
    let Some(spot) = HospitalSpot::parse(key) else {
        log::warn!("--hospital={key}: expected inside|entrance");
        return;
    };
    let Some(pose) = world.hospital.as_ref().and_then(|h| h.spot_pose(spot)) else {
        log::warn!("--hospital={key}: this world has no hospital");
        return;
    };
    teleport_player_and_stream(gpu, render, world, actors, session, pose.xz, pose.yaw);
    if let Some(probe) = pose.probe {
        let physics = &mut world.physics;
        if let Some(hospital) = world.hospital.as_mut() {
            hospital.wait_built();
            hospital.sync_solid(physics, probe);
        }
        let floor = world
            .hospital
            .as_ref()
            .and_then(|h| h.floor_under(&world.physics, probe));
        match floor {
            Some(y) => set_height(render, actors, world, session, y),
            None => log::warn!("--hospital={key}: no floor found under the spot"),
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
