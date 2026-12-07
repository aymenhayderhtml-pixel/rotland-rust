//! Prop scattering for chunks: data types, placement rules and coverage sampling.
//!
//! Split by topic; every public name stays reachable as `crate::scatter::X`.

mod coverage;
mod ground;
mod placement;
mod seed;
mod types;

pub use placement::ScatterPlacer;
pub use types::{
    PropInstance, ScatterConfig, ScatterConfigData, ScatterLootData, ScatterRule, ScatterVisibility,
};
