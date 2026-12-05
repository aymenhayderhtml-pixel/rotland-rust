//! Horse configuration, coats, taming rules, follow/stay behavior, and list-based saving.

mod config;
pub mod bags;
pub mod care;
pub mod danger;
pub mod ride;
pub mod ride_run;
mod follow;
mod save;
mod state;
mod taming;

pub use config::HorseConfig;
pub use follow::follow_step;
pub use save::{from_save, to_save, to_save_with_care, to_save_with_health, HorseRecord, HorseSaveData, HORSE_SAVE_ID};
pub use state::{HorseCoat, HorseMode, TameOutcome, TamedHorse, WildTameState};
pub use taming::{apply_shot_scare, scare, tame_tick, try_feed};
