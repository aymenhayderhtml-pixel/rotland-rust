//! Rafts and skiffs for a 3D frame: each is one placed model at its water line, bobbing gently.
//! Docks are ordinary build parts, so the build renderer draws them.

use engine::Gpu;
use glam::Vec3;

use crate::app::state::{ActorsState, RenderState, WorldState};
use crate::props::Placed;

/// Adds every raft and skiff to the placed list. Nothing is added when the pack or the lake is missing.
pub(crate) fn raft_parts(
    gpu: &Gpu,
    render: &mut RenderState,
    actors: &ActorsState,
    world: &WorldState,
    time: f64,
    beds: &mut Vec<Placed>,
) {
    let (Some(lake), Some(pack)) = (
        world.world_gen.as_ref().and_then(|g| g.lake()),
        render.pack.as_ref(),
    ) else {
        return;
    };
    let time = time as f32;
    for raft in &actors.rafts.rafts {
        let tuning = raft.kind.tuning(&actors.rafts.cfg);
        // Slow up-and-down on the water; each raft starts its bob at its own spot.
        // new: DECISIONS 2026-12-11 (0.3 / 0.7 are phase offsets so rafts do not bob in lockstep)
        let bob = (time * tuning.bob_speed + raft.pos.x * 0.3 + raft.pos.y * 0.7).sin()
            * tuning.bob_amplitude_m;
        let y = lake.water_level + tuning.deck_height_m + bob;
        if let Some(slot) = render.library.get(&gpu.device, pack, raft.kind.model_stem(), false) {
            beds.push(render.library.place(
                slot,
                Vec3::new(raft.pos.x, y, raft.pos.y),
                raft.yaw,
                1.0,
            ));
        }
    }
}
