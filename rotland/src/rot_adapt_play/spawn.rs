//! One helper for every zombie spawner: pick the territory's variant, spawn with its look, and
//! remember the variant's traits. Spawners without a variant keep their own `base_look`.

use game::adapt::Variant;
use glam::Vec3;

use super::RotAdaptPlay;
use crate::region_play::RegionPlay;
use crate::zombies::Zombies;

/// Spawns one zombie of `kind` at `at`, with the Rot variant of that territory (Normal keeps `base_look`).
pub fn spawn_adapted(
    adapt: &mut RotAdaptPlay,
    region: &RegionPlay,
    z: &mut Zombies,
    kind: &str,
    at: Vec3,
    base_look: Option<&str>,
) -> Option<u64> {
    let variant = adapt.spawn_variant(region, at, z.adapt_roll());
    let look = super::variant_look(variant).or(base_look);
    let id = z.spawn_kind_look(kind, at, look)?;
    if variant != Variant::Normal {
        adapt.note_spawn(id, variant);
        z.adapt.insert(id, adapt.traits(variant));
    }
    Some(id)
}
