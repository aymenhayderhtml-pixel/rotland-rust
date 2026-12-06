//! Footprints (R88): short-lived marks left by steps in snow and mud (and on wet ground). A fixed
//! ring of prints, each fading out, like the bullet holes (`game_core::marks`). Numbers:
//! `data/footprints.json`. Drawing is in `rotland/src/footprints/`.

mod config;
mod pool;
#[cfg(test)]
mod tests;

pub use config::FootprintConfig;
pub use pool::{step_due, Footprint, FootprintPool, Surface, StepTrail};
