//! # World aging (V10 W7)
//!
//! The world decays with game days: street and house lamps die for good, fresh food
//! in loot gets rarer, and vines grow on more walls. Pure rules; rotland applies them.

mod config;
mod decay;
mod save;
mod vines;

#[cfg(test)]
mod tests;

pub use config::WorldAgingConfig;
pub use decay::{days_passed, fresh_food_chance, lamp_dead_share, lamp_is_dead, pos_hash};
pub use save::{journal_line, WorldAgingSave, SAVE_KEY};
pub use vines::{vine_strips, vine_wall_share, VineStrip, WallSpot};
