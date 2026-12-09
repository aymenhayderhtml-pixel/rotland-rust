//! Factions and reputation: four world factions whose standing changes trader prices,
//! refuses trade at the bottom, and is saved under "factions".

mod config;
mod save;
mod state;

pub use config::{FactionDef, FactionsConfig, FactionsLoadError, RepTierDef};
pub use state::{FactionState, TraderStanding, CAMP_TRADER_ID, FACTIONS_SAVE_ID};

#[cfg(test)]
mod tests;
