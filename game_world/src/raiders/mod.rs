//! Armed human raiders: Scrap Raiders groups at road checkpoints and roaming the
//! countryside. They patrol, notice the player through the stealth visibility rule,
//! shoot with a loose aim, take cover, and fight zombies. Everything here is pure
//! logic (no drawing, no GPU); `rotland/src/raiders/` wires it into the game.

mod ai;
mod config;
mod loot;
mod placement;
mod rng;
mod squad;
mod state;

pub use ai::{AiInput, AiOutput, RaiderShot, step_ai};
pub use config::{LootEntry, RaiderConfig};
pub use loot::roll_loot;
pub use placement::{CheckpointSpot, checkpoint_spots, roam_spot};
pub use rng::RaiderRng;
pub use squad::{RaiderDeath, RaiderFrame, RaiderWorld, Raiders};
pub use state::{FIRST_RAIDER_ID, Raider, RaiderAnim, RaiderState, RaiderTarget};

#[cfg(test)]
mod tests;
