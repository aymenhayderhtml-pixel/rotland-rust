//! Predators and zombies fight each other near the player, and prey runs from zombies (V10 W5 Z5).
//!
//! The whole pass is cheap by design: pairs are only checked every `checkInterval` seconds
//! (`data/animal_fights.json`) and only for animals and zombies near the player.
//! The pure targeting rules live in `fight`; applying them to the live animal simulation
//! lives in `apply`.

mod apply;
mod config;
mod fight;
#[cfg(test)]
mod tests;

pub use config::{AnimalFightsConfig, PredatorData};
pub use fight::{AnimalFightFrame, AnimalFightHit, AnimalFights, AnimalRow};
