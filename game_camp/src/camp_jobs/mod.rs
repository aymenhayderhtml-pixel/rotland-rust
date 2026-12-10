//! Camp member jobs (V10 B6): guard, farm, smelt, repair and haul.
//!
//! The player assigns jobs in the Workers tab of the camp board. The pure rules live here
//! (`data/camp_jobs.json` numbers); the director walks the workers to their spots
//! (`game_camp/src/camp/director.rs`) and `rotland/src/camp_jobs_play.rs` pays the work out.

mod config;
mod job;
mod state;

#[cfg(test)]
mod tests;

pub use config::{CampJobsConfigData, JobDef};
pub use job::JobKind;
pub use state::{CampJobEffects, CampJobsState};
