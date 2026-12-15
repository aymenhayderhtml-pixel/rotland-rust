//! Town reclaim (V10 N6): an overrun town is freed by kills and by clearing its plague nests.
//! A freed town gets a low threat and sends a supply drop every few days. Numbers come from
//! data/reclaim.json. Rotland does the kill count, the drops and the map marker.

mod config;
mod state;

#[cfg(test)]
mod tests;

pub use config::{DropLoot, OutpostConfig, ReclaimConfig};
pub use state::{RECLAIM_SAVE_ID, ReclaimState, TownReclaim};
