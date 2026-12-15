//! Fatigue numbers from `data/fatigue.json` (V10 W8 S7).

use serde::Deserialize;

/// Tuning for the fatigue bar. Every value comes from the data file.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FatigueConfig {
    pub per_game_hour: f32,
    pub per_sprint_sec: f32,
    pub per_melee_swing: f32,
    pub per_mine_hit: f32,
    pub regen_from: f32,
    pub regen_min_mul: f32,
    pub screen_edge_from: f32,
    pub pass_out_hours: f32,
    pub ground_rest_left: f32,
    #[serde(default)]
    pub wake_message: String,
}

impl Default for FatigueConfig {
    fn default() -> Self {
        Self {
            per_game_hour: 4.0,
            per_sprint_sec: 0.02,
            per_melee_swing: 0.5,
            per_mine_hit: 1.0,
            regen_from: 60.0,
            regen_min_mul: 0.5,
            screen_edge_from: 70.0,
            pass_out_hours: 2.0,
            ground_rest_left: 0.5,
            wake_message: "Gunfire at the camp wakes you".into(),
        }
    }
}

impl FatigueConfig {
    /// Reads `data/fatigue.json`; a missing or broken file gives the defaults.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/fatigue.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    }
}
