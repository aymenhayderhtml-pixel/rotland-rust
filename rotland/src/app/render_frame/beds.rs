//! Extra placed parts for a 3D frame: farm beds, toxic cloud puffs and base building.

use engine::Gpu;

use super::super::frame_input::build_mode;
use super::super::state::{ActorsState, PlaySide, RenderState, WorldState};

/// Farm beds: the soil, and the crop's model for its stage (Godot PlotNode).
pub(super) fn farm_beds(gpu: &Gpu, render: &mut RenderState, play: &PlaySide, beds: &mut Vec<crate::props::Placed>) {
    if let (Some(play_state), Some(pack)) = (play.play.as_ref(), render.pack.as_ref()) {
        for v in play_state.camp.farm.plot_views() {
            if let Some(slot) = render.library.get(&gpu.device, pack, "soil_plot", false) {
                beds.push(render.library.place(slot, v.position, 0.0, 1.0));
            }
            if let Some(model) = &v.stage_model
                && let Some(slot) = render.library.get(&gpu.device, pack, model, false)
            {
                beds.push(render.library.place(slot, v.position, 0.0, 1.0));
            }
        }
    }
}


/// Toxic cloud puffs from bloater bursts (R32-07).
pub(super) fn toxic_puffs(gpu: &Gpu, render: &mut RenderState, beds: &mut Vec<crate::props::Placed>) {
    if let Some(pack) = render.pack.as_ref() {
        render.toxic_cloud_view.fill_instances(&mut render.toxic_puff_scratch);
        if let Some(slot) = render.library.get(&gpu.device, pack, crate::toxic_cloud_view::PROP_NAME, false) {
            for puff in &render.toxic_puff_scratch {
                beds.push(crate::props::Placed {
                    model: slot,
                    matrix: puff.matrix(),
                    centre: puff.position,
                });
            }
        }
    }
}


/// Base building: placed parts and the ghost preview model.
pub(super) fn base_parts(
    gpu: &Gpu,
    render: &mut RenderState,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    world: &mut WorldState,
    beds: &mut Vec<crate::props::Placed>,
) {
    if let Some(pack) = render.pack.as_ref() {
        actors
            .grenades
            .fill_render_instances(&gpu.device, pack, &mut render.library, beds);
        // V10 W6 C4: placed gadgets and throwables in flight are drawn like props.
        if let Some(play_state) = play.play.as_ref() {
            play_state
                .gadgets
                .fill_render_instances(&gpu.device, pack, &mut render.library, beds);
        }
        build_mode::render_placed_and_ghost(
            &mut play.build_mode,
            &gpu.device,
            pack,
            &mut render.library,
            beds,
            &mut world.physics,
            play.breach.cfg.as_ref(),
        );
    }
}
