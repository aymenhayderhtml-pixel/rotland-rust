//! Night chase (V10 W6 Z6): the heat that loud acts build at night, the 4 levels it gives
//! (faster zombies, more of them called in, a runner group at level 4) and the doubled night XP.
//!
//! The rules here are pure; the game wiring lives in `rotland/src/night_chase_play.rs`.

pub mod chase;
pub mod config;
pub mod heat;

pub use chase::{ChaseInput, ChaseOutput, NightChase};
pub use config::{HeatRule, LevelRule, NightChaseConfig, NightRule, is_night, night_xp_multiplier};
pub use heat::Heat;
