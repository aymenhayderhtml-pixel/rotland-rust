//! Type definitions and layout configuration for camp upgrades.
//!
//! Split by topic; every public name stays reachable as `crate::camp_layout::types::X`.

mod config;
mod defaults;
mod values;

pub use config::CampLayoutConfigData;
pub use values::{CampLevels, CampNightLook, TowerCorner, WallLook};
