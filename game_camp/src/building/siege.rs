//! Pure base-siege simulation: zombies chasing the player damage blocking building parts.

mod config;
mod system;
mod targeting;

pub use config::SiegeConfig;
pub use system::{SiegeAttacker, SiegeEvent, SiegeFrame, SiegeSystem};
