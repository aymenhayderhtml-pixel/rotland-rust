//! The wet world (R88): a wetness value that rain raises and sun dries, the wet look of the ground,
//! and puddles in the low spots. The pure model is here; drawing is in `rotland/src/puddles/`.
//! Numbers: `data/wetness.json`.

mod config;
mod model;
mod puddles;
#[cfg(test)]
mod tests;

pub use config::{PuddleConfig, WetnessConfig};
pub use model::{rain_strength, Wetness};
pub use puddles::{fill, puddle_spots, Puddle};
