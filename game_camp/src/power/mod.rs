//! Power for the player's base: generators, solar panels, batteries, poles and floodlights.
//!
//! The pure rules live here (`data/power.json` numbers); the game wires them in
//! `rotland/src/power_play.rs`.

pub mod config;
pub mod grid;

pub use config::{
    BatteryDef, FloodlightDef, GeneratorDef, PowerConfigData, SolarDef,
};
pub use grid::{
    PowerFrame, PowerKind, PowerNode, PowerState, lit_floodlights, step, wire_distance,
};
