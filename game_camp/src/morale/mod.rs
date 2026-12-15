//! Camp morale and member traits (V10 N3).
//!
//! Each camp member has a profession, 1-2 traits and a morale value 0..max. Good nights
//! (food variety, comfort, beds, wins) raise morale; hunger, deaths, raids and no bed
//! lower it. Low morale slows jobs and may make a member leave. Pure logic: the camp
//! passes in the night report and random rolls (0..1).

mod config;
mod downed;
mod link;
mod rules;
mod save;
mod state;
#[cfg(test)]
mod tests;

pub use config::{MoraleChanges, MoraleConfig, ProfessionMult, TraitDef};
pub use link::load_morale_config;
pub use rules::{
    downed_death_chance, guard_skill, member_summary, nightly_delta, pick_traits, work_speed,
};
pub use state::{CampMember, CampMorale, DownedMember, NightReport, MORALE_SAVE_ID};
