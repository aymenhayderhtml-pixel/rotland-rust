//! Pre-render setup for a 3D frame: graphics preset, bench/pose, hot-reload, streaming, and placed parts.

use engine::Gpu;

use super::super::state::{
    ActorsState, AudioState, PlaySide, PlayerPose, RenderState, SessionState, UiState, WorldState,
};
use super::{beds, boat_pose, boats, cars, graphics, prep, ride_pose, stream, torches, train};

/// Outputs of the pre-render setup before checking for an active renderer and streamer.
pub(super) struct FrameParts {
    pub player_pose: Option<PlayerPose>,
    pub beds: Vec<crate::props::Placed>,
    pub car_draw_states: Vec<game::CarDrawState>,
}

/// Applies graphics quality, prepares player pose, streams chunks, and collects placed prop parts.
pub(super) fn prepare_frame(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &mut SessionState,
    audio: &mut AudioState,
) -> FrameParts {
    graphics::apply(render, world, ui, session);
    // R86: the ragdoll cap follows the graphics preset (none on Low).
    let quality = graphics::quality_name(ui, session);
    if let Some(z) = actors.zombies.as_mut() {
        z.ragdolls.set_quality(quality);
    }
    let player_pose = prep::bench_and_pose(gpu, render, world, actors, play, ui, session, audio);
    if ui.dev_panel.reload_wanted {
        ui.dev_panel.reload_wanted = false;
        let msg = crate::hot_reload::run(&mut ui.dev_panel.data_store, render.post.as_mut(), &gpu.device);
        log::info!("{msg}");
        ui.dev_panel.status_msg = Some(msg);
    }
    // R73: the free-fly camera, else a scene's fixed camera, replaces the game camera for this frame.
    render.camera = super::super::free_fly_glue::draw_camera(&ui.dev_panel, crate::scene::active_camera().as_ref(), render.camera);
    stream::stream_world(gpu, render, world, play, actors);
    // Farm beds, cars, toxic puffs and base building go into the placed list, in this order
    let mut beds = std::mem::take(&mut render.scratch_beds);
    beds.clear();
    beds::farm_beds(gpu, render, play, &mut beds);
    torches::torch_parts(gpu, render, play, &mut beds);
    let car_draw_states = cars::car_parts(gpu, render, actors, &mut beds);
    crate::bike_visuals::bike_parts(gpu, render, actors, &mut beds);
    boats::boat_parts(gpu, render, actors, world, &mut beds);
    // V10 RD: rafts and skiffs float and bob on the water
    crate::rafts::raft_parts(gpu, render, actors, world, session.play_time, &mut beds);
    train::train_parts(gpu, render, actors, world, &mut beds);
    boat_pose::oar_parts(gpu, render, actors, world, session.play_time, &mut beds);
    ride_pose::saddle_parts(gpu, render, actors, &mut beds);
    beds::toxic_puffs(gpu, render, &mut beds);
    beds::base_parts(gpu, render, play, actors, world, &mut beds);
    FrameParts {
        player_pose,
        beds,
        car_draw_states,
    }
}
