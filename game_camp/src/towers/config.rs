//! The radio tower numbers, read from `data/towers.json`.

use serde::Deserialize;

/// Every radio tower number and name (data/towers.json).
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TowerConfigData {
    /// How many towers are placed.
    pub count: u32,
    /// Towers are searched this far around the world origin.
    pub search_radius_m: f32,
    /// Grid step of the search.
    pub search_step_m: f32,
    /// How far around a point the ground is compared to score a hill.
    pub hill_probe_m: f32,
    /// Minimum distance between two towers.
    pub min_spacing_m: f32,
    /// The map fog revealed around a climbed tower.
    pub reveal_radius_m: f32,
    /// How long E is held to climb.
    pub climb_seconds: f32,
    /// How close the player must stand to climb.
    pub interact_range_m: f32,
    /// Height of the top platform above the base.
    pub top_height_m: f32,
    /// Half size of the top platform.
    pub platform_half_m: f32,
    /// Half distance of the legs from the middle.
    pub leg_half_m: f32,
    /// Height of the leg colliders.
    pub leg_height_m: f32,
    /// Model id in the pack.
    pub model: String,
    /// Map pin label after a climb.
    pub marker_label: String,
    /// Map pin colour after a climb (a `PinColor` key).
    pub marker_color: String,
}

impl TowerConfigData {
    /// Reads data/towers.json from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/towers.json");
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and checks the tower numbers.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Checks the numbers are usable (a bad file turns towers off instead of panicking).
    pub fn validate(&self) -> Result<(), String> {
        if self.count == 0 {
            return Err("towers count must be at least 1".to_string());
        }
        if self.search_step_m <= 0.0 || !self.search_step_m.is_finite() {
            return Err("towers searchStepM must be above 0".to_string());
        }
        if self.search_radius_m < self.search_step_m || !self.search_radius_m.is_finite() {
            return Err("towers searchRadiusM must be at least searchStepM".to_string());
        }
        if self.hill_probe_m <= 0.0 || !self.hill_probe_m.is_finite() {
            return Err("towers hillProbeM must be above 0".to_string());
        }
        if self.min_spacing_m < 0.0 || !self.min_spacing_m.is_finite() {
            return Err("towers minSpacingM must be 0 or more".to_string());
        }
        if self.reveal_radius_m < 0.0 || !self.reveal_radius_m.is_finite() {
            return Err("towers revealRadiusM must be 0 or more".to_string());
        }
        if self.climb_seconds <= 0.0 || !self.climb_seconds.is_finite() {
            return Err("towers climbSeconds must be above 0".to_string());
        }
        if self.interact_range_m <= 0.0 || !self.interact_range_m.is_finite() {
            return Err("towers interactRangeM must be above 0".to_string());
        }
        if self.top_height_m <= 0.0 || !self.top_height_m.is_finite() {
            return Err("towers topHeightM must be above 0".to_string());
        }
        Ok(())
    }
}
