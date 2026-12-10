//! Camp member jobs (V10 B6): guard, farm, smelt, repair and haul.
//!
//! The player assigns jobs in the Workers tab of the camp board. The pure rules live here
//! (`data/camp_jobs.json` numbers); the director walks the workers to their spots
//! (`game_camp/src/camp/director.rs`) and `rotland/src/camp_jobs_play.rs` pays the work out.

mod config;
mod job;
mod save;
mod state;

#[cfg(test)]
mod tests;

pub use config::{CampJobsConfigData, JobDef};
pub use job::JobKind;
pub use save::{SAVE_ID as JOBS_SAVE_ID, farm_growth_boost};
pub use state::{CampJobEffects, CampJobsState};
