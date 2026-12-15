//! Inside worlds in the game (V10 W3): the runtime around `world::inside_world`.
//! `data/inside_worlds.json` lists every interior (the mountain mine is entry #1); `mine.rs`
//! resolves the mine's entry for this world's placement.

pub mod bunker;
pub mod entry_play;
// shortcut: hollow_entry has no caller outside tests yet, the W6 layout pass wires it, then drop this allow.
#[allow(dead_code)]
mod hollow; // new: v3 W6 the Hollow (data entry only so far)
mod hospital;
mod mall;
mod mine;
pub mod sewers;

pub use bunker::{bunker_inside, warn_on_mismatch as warn_bunker_on_mismatch};
pub use hospital::hospital_inside;
pub use mall::mall_inside;
pub use sewers::{sewers_inside, warn_on_mismatch as warn_sewers_on_mismatch};
#[cfg(test)]
pub use bunker::bunker_entry;
#[cfg(test)]
pub use hospital::{hospital_entry, HOSPITAL_INSIDE_ID};
#[cfg(test)]
pub use mall::{mall_entry, MALL_INSIDE_ID};
#[cfg(test)]
pub use sewers::sewers_entry;
pub use mine::{mine_entry, mine_inside, warn_on_mismatch};

use glam::Vec3;
use world::inside_world::{InsideLayout, InsideView, InsideWorldDef};

/// One inside world in the running game: its data entry resolved against a placement.
#[derive(Debug, Clone)]
pub struct InsideWorld {
    pub def: InsideWorldDef,
    /// Part numbers seen from outside (resolved from `def.outsideParts`).
    pub outside: Vec<usize>,
    /// The portal (entrance) in world metres.
    pub portal: Vec3,
}

impl InsideWorld {
    /// The part the camera is in and whether it is in inside mode (see `classify`).
    pub fn view(&self, layout: &dyn InsideLayout, local: Vec3) -> InsideView {
        world::inside_world::classify(layout, &self.outside, local)
    }
}

#[cfg(test)]
mod tests;
