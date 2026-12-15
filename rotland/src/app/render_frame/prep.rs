//! Start of a 3D frame: builds the world picked on the menu, applies the bench camera and reads the player pose.

use engine::Gpu;
use glam::Vec3;

use super::super::start_world::start_world;
use super::super::state::{ActorsState, AudioState, PlaySide, PlayerPose, RenderState, SessionState, UiState, WorldState};

/// Builds the picked world (first frame), applies the bench camera and returns the player pose.
pub(super) fn bench_and_pose(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &mut SessionState,
    audio: &mut AudioState,
) -> Option<PlayerPose> {
    // New game / Continue: build the picked world here, where the GPU is
    if let Some((seed, file)) = session.pending_world.take() {
        session.seed = seed;
        start_world(gpu, file, render, world, actors, play, ui, session, audio);
    }
    if let Some(bench) = session.bench.as_mut() {
        if bench.fixed_camera.is_none() {
            bench.init_fixed(render.camera, actors.player);
        }
        if let Some(cam) = bench.fixed_camera {
            render.camera = cam;
        }
        if let Some(pos) = bench.fixed_player_pos {
            actors.player = pos;
            if let Some(p) = actors.player_ctrl.as_mut() {
                p.position = pos;
                p.velocity = Vec3::ZERO;
            }
        }
        bench.update_instances(gpu, &mut render.library, render.pack.as_ref(), world);
    }
    let player_pose = actors.player_pose();
    if let (Some(model), Some(pv), Some(pack)) = (
        render.pending_weapon_model.take(),
        actors.player_visual.as_mut(),
        render.pack.as_ref(),
    ) {
        pv.set_weapon(&gpu.device, pack, model.as_deref());
    }
    // V10 P3 RG: the held shield is drawn on the left forearm.
    let shield_id = actors.shield.as_ref().map(|(id, _)| id.clone());
    if let (Some(pv), Some(pack)) = (actors.player_visual.as_mut(), render.pack.as_ref()) {
        pv.set_shield(&gpu.device, pack, shield_id.as_deref());
    }
    if let (Some(pv), Some(pack)) = (actors.player_visual.as_mut(), render.pack.as_ref()) {
        super::super::anim_shot::apply_pending_pose(&mut session.anim_shot, pv, pack);
    }
    player_pose
}
