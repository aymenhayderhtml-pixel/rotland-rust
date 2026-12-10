//! Placeable traps (V10 W5 B3): pure rules for spike strips, barbed wire, blade traps,
//! tripwire flares and auto turrets: trigger radius, damage, slow and wear (uses), plus the
//! `traps` save. Rotland places them from build mode, applies their hits and draws them.

mod config;
mod state;
mod trigger;

#[cfg(test)]
mod tests;

pub use config::{TrapConfigData, TrapKindDef};
pub use state::{TRAPS_SAVE_ID, Trap, Traps};
pub use trigger::{TrapEvent, TrapTarget};
