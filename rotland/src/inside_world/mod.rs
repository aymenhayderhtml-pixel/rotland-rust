//! Inside worlds in the game (V10 W3): the runtime around `world::inside_world`.
//! `data/inside_worlds.json` lists every interior (the mountain mine is entry #1); `mine.rs`
//! resolves the mine's entry for this world's placement.

mod mine;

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
