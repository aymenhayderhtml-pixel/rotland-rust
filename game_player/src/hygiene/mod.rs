//! Hygiene (V10 W5 S6): dirty water, the gas mask, its filter and badlands toxic air.
//! Numbers come from `data/hygiene.json`; the mask and filter are saved under `hygiene`.

mod config;
mod state;
#[cfg(test)]
mod tests;
mod water;

pub use config::HygieneConfig;
pub use state::{HYGIENE_SAVE_ID, HygieneState, HygieneTick};
pub use water::{BOILED_WATER_ITEM, DIRTY_WATER_ITEM, DrinkOutcome, drink_outcome};
