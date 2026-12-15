//! Town reclaim in the game (V10 N6): the runtime, the kill count, the freeing of overrun towns,
//! supply drops and the map markers. Rules in `game_camp::reclaim`.
//! V10 P3 RF adds the outpost (trader stall, safe bed, supply crate) and its HUD line.

mod hud;
mod play;
mod props;
mod step;

pub use hud::draw as draw_hud;
pub use play::{ReclaimPlay, SupplyDrop};
pub use step::step;
