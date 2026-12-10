//! Traps in the game (V10 W5 B3): the runtime, the build-mode placement, the trigger step with
//! hits, flare light and noise, and the `traps` save. Rules in `game_camp::traps`.

mod place;
mod play;
mod step;

#[cfg(test)]
mod tests;

pub use place::{is_trap_part, try_place, try_remove, update_ghost};
pub use play::TrapPlay;
pub use step::step;
