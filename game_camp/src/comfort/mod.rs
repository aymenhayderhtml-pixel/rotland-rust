//! Comfort at camp (V10 S4): a 0..15 score from cozy things near the player, and the
//! "Rested" buff (faster stamina regen and skill XP) earned by resting a while there.
//!
//! Everything here is pure logic: the game loop passes in what is near the player
//! (prop model ids, a lit fire, a roof over the head) and what it reads back is the
//! score and the buff timers.

mod config;
mod save;
mod score;
mod state;

pub use config::{ComfortBuff, ComfortCategory, ComfortConfig};
pub use score::{score, ComfortInput};
pub use state::{ComfortState, ComfortTick, COMFORT_SAVE_ID};

#[cfg(test)]
mod tests;
