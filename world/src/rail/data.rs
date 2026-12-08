//! `data/train.json`: the rail line's stations, route and geometry numbers.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// One station entry: the town it serves and the name shown on the sign.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StationDef {
    pub town: String,
    pub name: String,
}

/// Rail geometry and placement numbers (the running-train numbers are read by `game_player::train`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RailData {
    pub track_half_width_m: f32,
    pub track_flatten_edge_m: f32,
    /// How far the graded bed may cut or fill under the track (keeps the edge slope gentle).
    pub max_bed_offset_m: f32,
    pub point_spacing_m: f32,
    pub smooth_window_m: f32,
    pub station_margin_m: f32,
    pub platform_offset_m: f32,
    pub platform_length_m: f32,
    pub track_piece_m: f32,
    pub stations: Vec<StationDef>,
    /// Town keys in running order (a loop back to the first).
    pub route: Vec<String>,
}

impl RailData {
    /// Loads `data/train.json` from the repo.
    pub fn load() -> Result<Self, String> {
        let path = paths::try_repo_path("data/train.json")
            .map_err(|e| format!("data/train.json: {e}"))?;
        Self::load_from_file(path)
    }

    /// Loads the rail numbers from an explicit file.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let json = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&json)
    }

    /// Parses the rail numbers from JSON text.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let data: Self =
            serde_json::from_str(json).map_err(|e| format!("failed to parse train JSON: {e}"))?;
        data.validate()?;
        Ok(data)
    }

    fn validate(&self) -> Result<(), String> {
        if self.point_spacing_m <= 0.0 {
            return Err("train.json point_spacing_m must be positive".to_string());
        }
        if self.track_piece_m <= 0.0 {
            return Err("train.json track_piece_m must be positive".to_string());
        }
        if self.route.len() < 2 {
            return Err("train.json route needs at least 2 towns".to_string());
        }
        for town in &self.route {
            if !self.stations.iter().any(|s| &s.town == town) {
                return Err(format!("train.json route town '{town}' has no station entry"));
            }
        }
        Ok(())
    }

    /// The station entry for a town key.
    pub fn station(&self, town: &str) -> Option<&StationDef> {
        self.stations.iter().find(|s| s.town == town)
    }
}
