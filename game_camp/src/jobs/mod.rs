//! Job tracker: one HUD list for bounties, guild tasks and radio distress calls.

mod config;
mod tracker;

pub use config::TrackerConfig;
pub use tracker::{cap_rows, job_rows, JobRow, JobSource};
