//! Layered clothing (V10 S2): seven layers with warmth, waterproofing and bite/slash armor.
//!
//! The pure rules are here; the numbers are in `data/clothing.json` and the items
//! themselves in `data/items.json`. The game keeps the state in `PlayState` and
//! saves it under the `clothing` key.

mod armor;
mod config;
mod save;
mod slots;
mod state;
mod warmth;
mod wetness;

#[cfg(test)]
mod tests;

pub use config::{ClothingConfig, ClothingItemDef, ClothingWetnessConfig};
pub use slots::ClothingSlot;
pub use state::{ClothingState, EquipOutcome};

/// Save key of the clothing state (`systems.extra`).
pub const SAVE_ID: &str = "clothing";
