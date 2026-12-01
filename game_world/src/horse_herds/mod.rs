//! Wild horse herds: deterministic spawn sync, calm/graze/wander/rear/flee AI, and throttling.

mod ai;
mod herd;
mod motion;

pub use ai::WildHorseState;
pub use herd::{HorseHerds, WildHorse};

/// Simulation parameters for wild horse herds (wired from `HorseConfig` / `data/horse.json` in R51-06a).
#[derive(Clone, Debug, PartialEq)]
pub struct HerdStepConfig {
    pub walk_speed_mps: f32,
    pub trot_speed_mps: f32,
    pub gallop_speed_mps: f32,
    pub sprint_threshold_mps: f32,
    pub scare_sprint_range_m: f32,
    pub loud_noise_min_radius_m: f32,
    pub rear_range_m: f32,
    pub rear_seconds: f32,
    pub flee_seconds: f32,
    pub active_radius_m: f32,
    pub throttle_radius_m: f32,
    pub throttle_step_sec: f32,
    pub max_health: f32,
    pub wander_radius_m: f32,
    pub graze_min_sec: f32,
    pub graze_max_sec: f32,
    pub body_seconds: f32,
    pub hurt_seconds: f32,
}

impl Default for HerdStepConfig {
    fn default() -> Self {
        Self {
            // new: DECISIONS 2026-12-01 (horse.json walkSpeedMps)
            walk_speed_mps: 1.6,
            // new: DECISIONS 2026-12-01 (horse.json trotSpeedMps)
            trot_speed_mps: 4.0,
            // new: DECISIONS 2026-12-01 (horse.json gallopSpeedMps)
            gallop_speed_mps: 9.0,
            // new: DECISIONS 2026-12-01 (horse.json sprintThresholdMps)
            sprint_threshold_mps: 4.8,
            // new: DECISIONS 2026-12-01 (horse.json scareSprintRangeM)
            scare_sprint_range_m: 16.0,
            // new: DECISIONS 2026-12-01 (horse.json loudNoiseMinRadiusM)
            loud_noise_min_radius_m: 12.0,
            // new: DECISIONS 2026-12-01 (horse.json rearRangeM)
            rear_range_m: 7.0,
            // new: DECISIONS 2026-12-01 (horse.json rearSeconds)
            rear_seconds: 0.9,
            // new: DECISIONS 2026-12-01 (horse.json fleeSeconds)
            flee_seconds: 6.0,
            // new: DECISIONS 2026-12-01 (horse.json activeRadiusM)
            active_radius_m: 180.0,
            // new: DECISIONS 2026-12-01 (horse.json throttleRadiusM)
            throttle_radius_m: 90.0,
            // new: DECISIONS 2026-12-01 (horse.json throttleStepSec)
            throttle_step_sec: 0.25,
            // new: DECISIONS 2026-12-01 (horse.json maxHealth)
            max_health: 100.0,
            // new: DECISIONS 2026-12-01 (calm herd wander radius around home)
            wander_radius_m: 18.0,
            // new: DECISIONS 2026-12-01 (minimum graze pause duration)
            graze_min_sec: 4.0,
            // new: DECISIONS 2026-12-01 (maximum graze pause duration)
            graze_max_sec: 9.0,
            // new: DECISIONS 2026-12-01 (dead horse body persistence before removal)
            body_seconds: 15.0,
            // new: DECISIONS 2026-12-01 (hurt one-shot clip duration)
            hurt_seconds: 0.5,
        }
    }
}
