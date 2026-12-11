//! Boss zombies (V10 Z4): one per place, with health phases, armor rules and abilities.
//! Numbers come from `data/bosses.json`; this folder has no world or render code.

pub mod config;
pub mod state;

#[cfg(test)]
mod tests;

pub use config::{BossAbilities, BossArmor, BossConfig, BossDef, BossPhase};
pub use state::{hit_multiplier, phase_index_for, BossAction, BossState, HitOutcome};
