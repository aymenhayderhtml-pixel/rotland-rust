//! Pure runtime AI and state for hired guild teammates following, guarding, and fighting.

pub mod ai_config;
pub mod bt;
mod config;
pub mod cover;
mod geometry;
mod guard_post;
pub mod lines;
mod order_hold;
pub mod order_keys;
mod smart_step;
mod squad;
mod targeting;
mod tick;
mod tuning;
mod types;
pub mod utility;

pub use ai_config::CompanionAiConfig;
pub use config::CompanionConfig;
pub use lines::{CompanionLinesConfig, DialogSpeakerState, FactMap, MatchedLine, select_best_line};
pub use squad::CompanionSquad;
pub use types::{
    CompanionAnim, CompanionContext, CompanionDraw, CompanionEvent, CompanionTarget,
    CompanionWorld,
};
pub use utility::CompanionIntent;
