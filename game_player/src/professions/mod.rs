//! Professions, traits and sandbox options for a new game (V10 P2).
//!
//! The numbers live in `data/professions.json` (the eight professions and their
//! starting kits) and `data/traits.json` (the good and bad traits and their point
//! costs). `NewGameSetup` is what the new game screen picks; it is saved under the
//! save key `profession`.

mod config;
mod mods;
mod setup;
mod state;

#[cfg(test)]
mod tests;

pub use config::{KitEntry, ProfessionDef, ProfessionsData, TraitDef, TraitEffects, TraitsData};
pub use mods::TraitMods;
pub use setup::{NewGameSetup, Sandbox, StartPlan, start_plan};
pub use state::{ProfessionState, SAVE_ID};
