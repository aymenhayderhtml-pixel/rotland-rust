//! Parses `data/metro.json` (New Halden) and checks it before the city is built.
//!
//! Split by topic; every public name stays reachable as `crate::metro::config::X`.

mod rooftops;
mod types;
mod validate;

pub use crate::metro::herds::{HerdsConfig, HerdsDistrictCount};
pub use rooftops::{FireEscapesConfig, ParapetTopConfig, RooftopsConfig};
pub use types::{
    DistrictTowers, DistrictsConfig, HighwayConfig, JamConfig, LobbyProp, MetroConfig,
    ReservedArea, SetbackSpec, SkylineConfig, TowersConfig, WeightedModel,
};
