//! The death bag drawn as a backpack on the ground where the player fell.

use std::sync::atomic::{AtomicBool, Ordering};

use crate::props::{Placed, PropLibrary};

/// The pack model of the bag (an existing backpack, `assets/models/gear/backpack_large.glb`).
const BAG_MODEL: &str = "backpack_large";

static MISSING_WARNED: AtomicBool = AtomicBool::new(false);

/// The drawn bag, or nothing when there is no bag or the model is missing from the pack.
pub fn placed(
    bag: Option<&game::difficulty::DeathBag>,
    device: &wgpu::Device,
    pack: &pack::ModelPack,
    library: &mut PropLibrary,
) -> Vec<Placed> {
    let Some(bag) = bag else {
        return Vec::new();
    };
    match library.get(device, pack, BAG_MODEL, false) {
        Some(slot) => vec![library.place(slot, bag.pos, 0.0, 1.0)],
        None => {
            if !MISSING_WARNED.swap(true, Ordering::Relaxed) {
                log::warn!("death bag: model {BAG_MODEL} is not in the pack; the bag is not drawn");
            }
            Vec::new()
        }
    }
}
