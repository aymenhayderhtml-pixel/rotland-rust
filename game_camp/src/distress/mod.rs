//! Radio Distress: rescue calls on offer, accepted by the player, and saved.

mod config;
mod pick;
mod save;
mod state;

pub use config::{DistressConfig, JobsLoadError, TrackerConfig};
pub use pick::pick_offers;
pub use state::{DistressAcceptError, DistressCall, DistressState};
