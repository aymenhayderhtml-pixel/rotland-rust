//! The running-train numbers from `data/train.json`.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Speed, timetable, boarding reach, ride seat, danger chances and zombie counts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TrainConfig {
    pub speed_mps: f32,
    pub stop_seconds: f32,
    pub board_radius_m: f32,
    pub car_spacing_m: f32,
    pub car_seat_along_m: f32,
    pub car_seat_up_m: f32,
    pub ride_camera_back_m: f32,
    pub ride_camera_up_m: f32,
    pub block_chance: f32,
    pub wreck_share: f32,
    pub block_zombies: usize,
    pub block_clear_radius_m: f32,
    pub climb_chance: f32,
    pub climb_zombies: usize,
}

impl TrainConfig {
    /// Loads `data/train.json` from the repo.
    pub fn load() -> Result<Self, String> {
        let path = paths::try_repo_path("data/train.json")
            .map_err(|e| format!("data/train.json: {e}"))?;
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
            serde_json::from_str(json).map_err(|e| format!("failed to parse train JSON: {e}"))?;
        if cfg.speed_mps <= 0.0 || cfg.stop_seconds < 0.0 {
            return Err("train.json speed_mps must be positive and stop_seconds not negative".to_string());
        }
        Ok(cfg)
    }

    /// The train JSON shipped with the game.
    pub fn embedded() -> Self {
        Self::from_json(include_str!("../../../data/train.json"))
            .expect("data/train.json must be valid TrainConfig JSON")
    }
}
