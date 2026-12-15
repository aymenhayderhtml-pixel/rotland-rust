//! Roadside events: a roll every N metres of road, each event seen once. Pure logic; the rotland
//! side spawns what the hit asks for.

pub mod config;
pub mod state;

#[cfg(test)]
mod tests;

pub use config::{RoadDrop, RoadEventDef, RoadEventKind, RoadEventsConfig};
pub use state::{ROAD_EVENTS_SAVE_ID, PendingRoadEvent, RoadEventHit, RoadEventsState};
