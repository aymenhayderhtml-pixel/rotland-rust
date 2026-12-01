//! Horse configuration, coats, taming rules, follow/stay behavior, and list-based saving.

mod config;
mod follow;
mod save;
mod state;
mod taming;

pub use config::HorseConfig;
pub use follow::{behind_player, follow_step};
pub use save::{from_save, to_save, HorseRecord, HorseSaveData, HORSE_SAVE_ID};
pub use state::{HorseCoat, HorseMode, TameOutcome, TamedHorse, WildTameState};
pub use taming::{apply_shot_scare, scare, tame_tick, try_feed};
