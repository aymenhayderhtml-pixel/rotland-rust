//! Mantling onto high ledges and the sprint slide (V10 C6).
//!
//! Mantling pulls the player up a 1.2-2.2 m ledge after a jump, reusing the
//! ladder climb pose. The slide drops the capsule low on sprint + crouch and
//! keeps the sprint momentum for a moment. All numbers live in `data/mantle.json`.

mod config;
mod probe;
mod slide;
mod state;

pub use config::{MantleConfig, SlideConfig};
pub use probe::{MantlePlan, find_mantle};
pub use slide::SlideState;
pub use state::MantleState;

/// Full-body clip reused for the mantle pull-up (the ladder climb pose).
pub const MANTLE_CLIP: &str = "ladder_climb";
