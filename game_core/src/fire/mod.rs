//! Fire spread (R89): grass, bush and wood burn, spread with the wind, char, and go out in rain or
//! on wet ground. The pure model is here; the game hooks (molotovs, damage, flames, marks) are in
//! `rotland/src/fire_play/`. Numbers: `data/fire.json`.

mod config;
mod grid;
mod spread;
#[cfg(test)]
mod tests;

pub use config::{FireConfig, FireDamage, FireDraw, FuelDef, FuelKind, FuelTable, MolotovFire};
pub use grid::{CellState, FireCounts, FireEnv, FireGrid};
pub use spread::{damage_per_s, roll, spread_rate, wind_factor};
