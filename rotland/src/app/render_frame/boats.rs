//! Rowing boats for a 3D frame: each boat is one placed `rowing_boat` model at its water line.

use engine::Gpu;

use super::super::state::{ActorsState, RenderState, WorldState};

/// Adds every boat to the placed list. Nothing is added when the pack or the lake is missing.
pub(super) fn boat_parts(
    gpu: &Gpu,
    render: &mut RenderState,
    actors: &ActorsState,
    world: &WorldState,
    beds: &mut Vec<crate::props::Placed>,
) {
    let (Some(boats), Some(lake), Some(pack)) = (
        actors.boats.as_ref(),
        world.world_gen.as_ref().and_then(|g| g.lake()),
        render.pack.as_ref(),
    ) else {
        return;
    };
    for d in boats.instances(lake) {
        if let Some(slot) = render.library.get(&gpu.device, pack, "rowing_boat", false) {
            beds.push(render.library.place(slot, d.pos, d.yaw, 1.0));
        }
    }
}
