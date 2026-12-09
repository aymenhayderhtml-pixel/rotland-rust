//! Placeable workstations (V10-W3 B5): furnace, chemistry bench, reloading bench,
//! tanning rack and rain collector. Stations stand where their build part stands;
//! each has a timer-based queue used with E.

pub mod config;
pub mod manager;
pub mod queue;

pub use config::{
    PassiveDef, StationDef, StationItem, StationRecipeDef, StationXp, WorkstationsConfig,
    WorkstationsConfigData, WorkstationsLoadError,
};
pub use manager::{
    PlacedStation, StationEvent, USE_FACING_DOT, USE_REACH, UseOutcome, WORKSTATIONS_SAVE_ID,
    WorkstationManager,
};
pub use queue::{FinishedJob, QueuedJob, StationQueue, merge_item};
