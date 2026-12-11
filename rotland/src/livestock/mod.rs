//! V10 Z7 wiring: pen livestock (chickens, goats, rabbits) and wire snares in the play state.
//! The rules are in `game::livestock`; the numbers are in `data/livestock.json`.

mod play;
mod step;

pub use play::{LIVESTOCK_SAVE_ID, LivestockPlay};
pub use step::step;
