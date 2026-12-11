//! Town reclaim in the game (V10 N6): the runtime, the kill count, the freeing of overrun towns,
//! supply drops and the map markers. Rules in `game_camp::reclaim`.

mod play;
mod step;

pub use play::ReclaimPlay;
pub use step::step;
