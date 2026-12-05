//! Hand torches (R77): standing next to each lit camp fire, as placed props of the `torch` model.
//! The lights for them are in `lamp_view` (same offsets, from data/lamps.json).

use engine::Gpu;
use glam::Vec3;

use super::super::state::{PlaySide, RenderState};

/// Adds one torch per offset around each lit camp fire to the placed list (main and shadow passes).
pub(super) fn torch_parts(gpu: &Gpu, render: &mut RenderState, play: &PlaySide, beds: &mut Vec<crate::props::Placed>) {
    let offsets = crate::lamp_view::torch_offsets();
    if offsets.is_empty() {
        return;
    }
    if let (Some(play_state), Some(pack)) = (play.play.as_ref(), render.pack.as_ref()) {
        let Some(slot) = render.library.get(&gpu.device, pack, "torch", false) else { return };
        for f in play_state.camp.campfires.campfires().iter().filter(|f| f.is_lit()) {
            let ground = f.position - Vec3::Y * game::ROOT_LIFT;
            for base in world::lamps::torch_bases(ground, &offsets) {
                beds.push(render.library.place(slot, base, 0.0, 1.0));
            }
        }
    }
}
