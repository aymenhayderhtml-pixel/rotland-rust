//! Horse breeds, barding (horse armor) and the mounted melee swing (V7). Pure logic.
//! Numbers come from `data/horse_gear.json`.

pub mod barding;
pub mod breeds;
pub mod mounted_swing;

pub use barding::BardingConfig;
pub use breeds::{Breed, BreedStats, HorseGearConfig};
pub use mounted_swing::{mounted_swing_hits, mounted_swing_takes, MountedSwingConfig};
