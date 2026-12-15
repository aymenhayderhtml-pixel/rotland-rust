//! Living region (v3 Wave 1): the map split into territories that take one strategy turn per game
//! day, even off-screen. Pure logic; `rotland/src/region_play/` wires it into the game.
//! API skeleton landed by Claude (2026-12-15); W1-LOGIC fills in the rules.

pub mod config;
pub mod lords;
pub mod orders;
pub mod rng;
pub mod rivals;
pub mod squads;
pub mod state;
pub mod tick;

#[cfg(test)]
mod lords_tests;
#[cfg(test)]
mod rivals_tests;
#[cfg(test)]
mod tests;

pub use config::{RegionConfig, TerritoryDef};
pub use orders::RegionOrder;
pub use state::{Caravan, REGION_SAVE_ID, RegionEvent, RegionState, Territory};
