//! V10 Z7 wiring: pen livestock (chickens, goats, rabbits) and wire snares in the play state.
//! V10 Q-B: wild animals near the farms, luring with food, pen drop-in, snare collection.
//! The rules are in `game::livestock`; the numbers are in `data/livestock.json`.

mod draw;
mod interact;
mod play;
mod step;
mod wild;

pub use draw::placed;
pub use interact::world_frame;
pub use play::{LIVESTOCK_SAVE_ID, LivestockPlay};
pub use step::step;
