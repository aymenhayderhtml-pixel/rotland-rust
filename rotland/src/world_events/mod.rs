//! V10 W6 W5: curveball world events in the game.
//!
//! The rules (which event, how long, what it changes) live in `game_camp::world_events`.
//! This module keeps the runtime: the day clock, the short HUD banner when an event starts,
//! the save value, and the one hook that sends the mega herd toward the player.

mod play;

pub use play::{lure_mega_herd, WorldEventsPlay};
