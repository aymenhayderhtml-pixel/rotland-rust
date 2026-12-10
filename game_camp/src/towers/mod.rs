//! Radio towers (V10 W5 W7): pure rules for the towers placed on hills, their map-fog reveal
//! radius and the `towers` save. Rotland draws them, adds the colliders and the climb.

mod config;
mod place;
mod state;

#[cfg(test)]
mod tests;

pub use config::TowerConfigData;
pub use place::{TowerSpot, place_towers};
pub use state::{TOWERS_SAVE_ID, Tower, Towers, reveal_tower_fog};
