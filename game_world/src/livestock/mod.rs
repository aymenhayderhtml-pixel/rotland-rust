//! V10 Z7: pen livestock (chickens, goats, rabbits) and wire snares. Pure rules; data in `data/livestock.json`.

mod animal;
mod config;
mod rng;
mod snare;

#[cfg(test)]
mod tests;

pub use animal::{PenOutput, PennedAnimal};
pub use config::{LivestockConfig, SnareConfig, SpeciesSpec};
pub use rng::LivestockRng;
pub use snare::{Snare, can_place_near_bush, catch_chance};
