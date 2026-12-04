//! Streaming for a 3D frame: uploads the chunks that need the GPU, applies fast travel and refreshes camp upgrades.

use engine::Gpu;
use glam::Vec3;

use super::super::state::{ActorsState, PlaySide, RenderState, WorldState};

/// Streams chunks (they need the GPU), moves the player on fast travel and refreshes the camp upgrade parts.
pub(super) fn stream_world(
    gpu: &Gpu,
    render: &mut RenderState,
    world: &mut WorldState,
    play: &mut PlaySide,
    actors: &mut ActorsState,
) {
    // Chunk uploads need the GPU, so streaming runs here rather than in update
    if let Some(streamer) = world.streamer.as_mut() {
        play.safe_house.sync_rope(streamer); // R44-05: rope rail and roof chunks follow the ladder
    }
    if let (Some(streamer), Some(pack)) = (world.streamer.as_mut(), render.pack.as_ref()) {
        streamer.update(
            &gpu.device,
            pack,
            &mut render.library,
            &mut world.physics,
            actors.player,
        );
        // R44-05 fast travel: stream to the target, then stand the player on the ground there
        if let Some(target) = play.safe_house.pending_travel.take() {
            let pos = crate::safe_house_travel::stream_to(
                &gpu.device,
                pack,
                &mut render.library,
                streamer,
                &mut world.physics,
                target,
            );
            actors.player = pos;
            if let Some(p) = actors.player_ctrl.as_mut() {
                p.position = pos;
                p.velocity = Vec3::ZERO;
            }
        }
    }
    // Camp upgrades: walls, gates, towers, workshop, doctor, mechanic
    let camp_site = world
        .world_gen
        .as_ref()
        .and_then(|g| g.settlements().first().cloned());
    if let (Some(play_state), Some(pack), Some(site)) = (
        play.play.as_mut(),
        render.pack.as_ref(),
        camp_site.as_ref(),
    ) {
        let levels = play_state.camp.levels();
        let look = play_state.camp.night_look();
        // The camp settlement shows its breached palisade while the walls are Breached (R58-09)
        if let (Some(streamer), Some((layout, _))) =
            (world.streamer.as_mut(), play_state.camp.upgrade_view.guard_inputs())
        {
            streamer.set_camp_model(layout.settlement_model_for(look.wall));
        }
        play_state.camp.upgrade_view.update(
            &gpu.device,
            pack,
            &mut render.library,
            &mut world.physics,
            site,
            levels,
            look,
        );
    }
}
