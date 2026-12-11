//! The handcar and train upgrade numbers from `data/handcar.json`.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Prices and slots of the three train car upgrades.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UpgradeConfig {
    pub armored_cost: u32,
    pub turret_cost: u32,
    pub cargo_cost: u32,
    pub cargo_extra_slots: usize,
    pub turret_range_m: f32,
    pub turret_cooldown_s: f32,
    /// Damage of one turret shot (QF). Data: handcar.json turret_damage.
    pub turret_damage: f32,
}

/// Pump speed, stamina, stop and boarding numbers for the handcar.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HandcarConfig {
    pub max_speed_mps: f32,
    pub pump_gain_mps: f32,
    pub pump_stamina_cost: f32,
    pub stamina_max: f32,
    pub stamina_regen_per_s: f32,
    pub tired_gain_mul: f32,
    pub coast_decel_mps2: f32,
    pub station_stop_seconds: f32,
    pub train_gap_m: f32,
    pub board_radius_m: f32,
    pub upgrades: UpgradeConfig,
}

impl HandcarConfig {
    /// Loads `data/handcar.json` from the repo.
    pub fn load() -> Result<Self, String> {
        let path = paths::try_repo_path("data/handcar.json")
            .map_err(|e| format!("data/handcar.json: {e}"))?;
        Self::load_from_file(path)
    }

    /// Loads from an explicit file.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let json = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&json)
    }

    /// Parses from JSON text.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let cfg: Self =
            serde_json::from_str(json).map_err(|e| format!("failed to parse handcar JSON: {e}"))?;
        if cfg.max_speed_mps <= 0.0 || cfg.pump_gain_mps <= 0.0 || cfg.stamina_max <= 0.0 {
            return Err("handcar.json speeds and stamina must be positive".to_string());
        }
        Ok(cfg)
    }

    /// The handcar JSON shipped with the game.
    pub fn embedded() -> Self {
        Self::from_json(include_str!("../../../data/handcar.json"))
            .expect("data/handcar.json must be valid HandcarConfig JSON")
    }
}
