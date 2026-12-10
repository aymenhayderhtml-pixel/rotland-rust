//! Bolt-on car armor (V10 W6 V2): five upgrades fitted from the vehicle bay.
//!
//! Each upgrade is a crafted item. Fitted pieces change the car's numbers (ram damage,
//! zombie damage, trunk room, fuel capacity, hull HP and speed) and are drawn on the car.
//! The set saves inside the car record, and all tuning is in `data/vehicle_armor.json`.

mod config;
mod effects;
mod state;

#[cfg(test)]
mod tests;

pub use config::{ArmorUpgradeDef, VehicleArmorConfig};
pub use effects::{ArmorEffects, armor_effects, armor_effects_with};
pub use state::{ARMOR_COUNT, ArmorKind, VehicleArmor};
