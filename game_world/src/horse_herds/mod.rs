//! Wild horse herds: deterministic spawn sync, calm/graze/wander/rear/flee AI, and throttling.

mod ai;
mod herd;
mod motion;
mod separation;
mod solids;

use std::path::Path;

use game_core::health::Health;
use glam::Vec3;
use serde::{Deserialize, Serialize};

pub use ai::WildHorseState;
use ai::WildHorseAI;
pub use herd::HorseHerds;
pub use motion::turn_towards;
pub use solids::SolidsConfig;

/// One live (or freshly dead) wild horse in an active herd.
#[derive(Clone, Debug)]
pub struct WildHorse {
    pub id: u64,
    pub wild_uid: u64,
    pub herd_uid: u64,
    pub coat_idx: u8,
    pub position: Vec3,
    pub yaw: f32,
    pub health: Health,
    pub clip: String,
    pub state: WildHorseState,
    pub speed: f32,
    pub home: Vec3,
    pub calm_hold: bool,
    /// Seconds left of the walk-away after a solid stopped this horse (R52-05).
    pub(super) solid_stuck_sec: f32,
    pub(super) ai: WildHorseAI,
}

impl WildHorse {
    pub fn is_dead(&self) -> bool {
        self.state == WildHorseState::Dead || self.health.is_dead()
    }
}

/// Simulation parameters for wild horse herds.
/// Shared horse.json fields are filled in by R51-06a; herd-only fields load from `data/horse_herds.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HerdStepConfig {
    // Shared with data/horse.json (filled in by R51-06a from HorseConfig)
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
    // Herd-only fields (loaded from data/horse_herds.json)
    pub wander_radius_m: f32,
    pub graze_min_sec: f32,
    pub graze_max_sec: f32,
    pub body_seconds: f32,
    pub hurt_seconds: f32,
    pub despawn_pad_m: f32,
    pub turn_rate_deg_per_sec: f32,
    pub min_spacing_m: f32,
    /// Solid-prop tuning (R52-05), loaded from `data/horse_solids.json` by `from_repo`.
    #[serde(skip)]
    pub solids: SolidsConfig,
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
            // data: horse_herds.json wanderRadiusM
            wander_radius_m: 18.0,
            // data: horse_herds.json grazeMinSec
            graze_min_sec: 4.0,
            // data: horse_herds.json grazeMaxSec
            graze_max_sec: 9.0,
            // data: horse_herds.json bodySeconds
            body_seconds: 15.0,
            // data: horse_herds.json hurtSeconds
            hurt_seconds: 0.5,
            // data: horse_herds.json despawnPadM
            despawn_pad_m: 35.0,
            // data: horse_herds.json turnRateDegPerSec
            turn_rate_deg_per_sec: 180.0,
            // data: horse_herds.json minSpacingM
            min_spacing_m: 2.5,
            solids: SolidsConfig::default(),
        }
    }
}

impl HerdStepConfig {
    /// Loads herd-only fields from `data/horse_herds.json` while keeping shared defaults.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::try_repo_path("data/horse_herds.json")
            .map_err(|e| format!("data/horse_herds.json: {e}"))?;
        Self::load_from_file(path)
    }

    /// Loads herd-only fields from an explicit JSON file path.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let json = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let mut cfg: Self = serde_json::from_str(&json)
            .map_err(|e| format!("failed to parse {}: {e}", path.display()))?;
        cfg.solids = SolidsConfig::from_repo()?;
        if cfg.turn_rate_deg_per_sec <= 0.0 || cfg.min_spacing_m < 0.0 || cfg.despawn_pad_m < 0.0 {
            return Err("horse_herds.json has invalid herd values".to_string());
        }
        Ok(cfg)
    }
}
