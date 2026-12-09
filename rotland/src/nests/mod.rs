//! Plague nests in the game (V10 W4 Z3): the runtime, the drawn model, hits, waves, ambient
//! spawns, daily town threat, the map marker and the `nests` save. Rules in `game_zombie::nests`.

mod play;
mod step;

#[cfg(test)]
mod tests;

pub use play::{NestPlay, FIRST_NEST_ID};
pub use step::step;
