//! Pure camp-nights system: rhythm, siege warning, wall damage, breach, and repair maths.

pub mod config;
pub mod learning;
pub mod messages;
pub mod rules;
pub mod runtime;
pub mod state;

pub use config::{CampNightsConfig, CampNightsTestMode};
pub use learning::{SiegeLearningConfig, SiegeMemory, SiegeSide};
pub use messages::{event_is_danger, event_message};
pub use rules::{
    away_siege_damage, first_siege_day, guard_anchor_point, hours_until_siege, inside_ring,
    is_night_hour, night_day, repair_take, ring_distance, to_local, to_world, wall_attack_spot,
};
pub use runtime::CampNights;
pub use state::{
    AttackerOrder, CampNightEvent, CampNightHud, CampNightInput, CampNightOut, CampNightsSave,
    NightKind, NightZombie,
};
