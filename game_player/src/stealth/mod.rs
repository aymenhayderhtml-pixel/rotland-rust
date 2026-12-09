//! Stealth: how easy the player is to notice (V10 C1).
//!
//! Pure rules only: visibility 0..1 from darkness (time of day or underground), crouching,
//! moving speed and the flashlight, plus the noise radius of footsteps. The zombie senses
//! multiply their notice range by the visibility; the HUD draws the eye and the noise ring.
//! Numbers come from `data/stealth.json`.

mod config;
mod noise;
#[cfg(test)]
mod tests;
mod visibility;

pub use config::StealthConfig;
pub use noise::noise_radius;
pub use visibility::{daylight, visibility, VisibilityInput};
