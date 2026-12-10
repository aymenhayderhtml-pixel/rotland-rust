//! Carry weight and encumbrance (V10 S5).
//!
//! Every item weighs something (its own kg, or a category default), gear raises
//! the carry limit, and going over it slows the walk until the player crawls.
//! The numbers are in `data/weight.json`; rig/pack capacity is on the clothing
//! entries in `data/clothing.json`.

mod carried;
mod config;
mod encumbrance;

#[cfg(test)]
mod tests;

pub use carried::{carried_weight, item_weight};
pub use config::{WeightConfig, WeightSteps};
pub use encumbrance::{
    CarryInputs, CarryLevel, Encumbrance, carry_limit, evaluate, gear_bonus_kg, gear_quick_slots,
};
