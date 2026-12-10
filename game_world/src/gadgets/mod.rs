//! Gadgets (V10 W6 C4): smoke grenades, hand flares, noise decoys, bear traps, C4 charges
//! and the detonator. Pure rules only: the throw arc, timers, radii and the save. The game
//! applies their effects (sight, lures, hits, blasts) in `rotland::gadgets`.

mod config;
mod effects;
mod state;

#[cfg(test)]
mod tests;

pub use config::{GadgetEffect, GadgetKindDef, GadgetsConfigData};
pub use effects::{GadgetEvent, blast_damage, in_radius, nearest_target};
pub use state::{FlyingGadget, Gadget, GadgetTarget, Gadgets, GADGETS_SAVE_ID};
