//! V10 P3 RE: draws the wild and penned livestock and the wire snares with the baked animal
//! models (`assets/models/animals/{chicken,goat,rabbit}`), with a small hop/peck bob.

use glam::Vec3;

use crate::app::frame_pens::pen_places;
use crate::app::state::WorldState;
use crate::props::{Placed, PropLibrary};

use super::play::LivestockPlay;

/// Space between penned animals, metres.
const PEN_SPACING_M: f32 = 0.7; // new: DECISIONS 2026-12-11 (three per row in the kennel pen; rough)
/// Animals per pen row.
const PEN_ROW: usize = 3;
/// The wire snare model (W0-BLENDER).
const SNARE_MODEL: &str = "snare";

/// The livestock props to draw this frame: wild animals, the pen animals and the set snares.
pub fn placed(
    livestock: &LivestockPlay,
    world: &WorldState,
    device: &wgpu::Device,
    pack: &pack::ModelPack,
    library: &mut PropLibrary,
    time: f32,
) -> Vec<Placed> {
    let mut out = Vec::new();
    let hop = livestock.hop_height_m();
    let period = livestock.hop_period_s();
    // Wild chickens, goats and rabbits near the farms (they follow the player once lured).
    for animal in livestock.wild() {
        let Some(slot) = library.get(device, pack, &animal.species, false) else {
            continue;
        };
        let y = world.height(animal.pos.x, animal.pos.y)
            + game::livestock::idle_bob(&animal.species, animal.clock, hop, period);
        out.push(library.place(slot, Vec3::new(animal.pos.x, y, animal.pos.y), animal.yaw, 1.0));
    }
    // Penned animals stand in the kennel pen, a small grid from the pen centre.
    if let Some((_, kennel)) = pen_places(world) {
        for (i, animal) in livestock.penned().iter().enumerate() {
            let Some(slot) = library.get(device, pack, &animal.species, false) else {
                continue;
            };
            let col = (i % PEN_ROW) as f32 - (PEN_ROW as f32 - 1.0) * 0.5;
            let row = (i / PEN_ROW) as f32;
            let x = kennel.centre.x + col * PEN_SPACING_M;
            let z = kennel.centre.z + row * PEN_SPACING_M;
            let clock = time + i as f32 * 0.37;
            let y = world.height(x, z) + game::livestock::idle_bob(&animal.species, clock, hop, period);
            out.push(library.place(slot, Vec3::new(x, y, z), kennel.yaw, 1.0));
        }
    }
    // Set snares: a low wire trap where each one lies.
    let Some(slot) = library.get(device, pack, SNARE_MODEL, false) else {
        return out;
    };
    for (_, at, _) in livestock.snare_spots() {
        let y = world.height(at.x, at.y);
        out.push(library.place(slot, Vec3::new(at.x, y, at.y), 0.0, 1.0));
    }
    out
}
