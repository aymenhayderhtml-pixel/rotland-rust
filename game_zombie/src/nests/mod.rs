//! Plague nests (V10 W4 Z3): pure rules for the nests placed in towns and the city, their HP and
//! defense waves, the daily town threat they add and the `nests` save. Rotland draws and spawns.

mod config;
mod place;
mod state;

#[cfg(test)]
mod tests;

pub use config::{NestConfigData, NestLootEntry};
pub use place::{place_nests, NestAnchor, NestSpot};
pub use state::{
    wave_offsets, Nest, NestHit, NestReward, Nests, NESTS_SAVE_ID,
};
