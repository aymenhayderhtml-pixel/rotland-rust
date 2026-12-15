//! Data-driven blizzard thresholds and gameplay multipliers from `data/blizzard.json`.

use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

/// Tunable parameters for winter blizzards loaded from `data/blizzard.json`.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default)]
pub struct BlizzardConfig {
    /// Minimum snow intensity (`0..=1`) required for winter snow to become a blizzard.
    pub snow_intensity_threshold: f32,
    /// Minimum storm intensity (`0..=1`) required for a winter storm to count as a blizzard.
    pub storm_min_intensity: f32,
    /// Factor applied to `WeatherLight::fog_mult` at full blizzard strength (`1.0`).
    pub fog_mult_at_full: f32,
    /// Extra ambient temperature drop in degrees Celsius outdoors at full blizzard strength.
    pub ambient_chill_c_at_full: f32,
    /// Multiplier on body cooling rate (`follow_rate`) outdoors at full blizzard strength.
    pub cold_rate_mult_at_full: f32,
    /// Multiplier on zombie player-visibility notice range at full blizzard strength.
    pub zombie_notice_scale_at_full: f32,
    /// Multiplier on player sprint stamina drain per second at full blizzard strength.
    pub sprint_cost_mult_at_full: f32,
}

impl Default for BlizzardConfig {
    fn default() -> Self {
        Self {
            // data: blizzard.json snow_intensity_threshold
            snow_intensity_threshold: 0.75,
            // data: blizzard.json storm_min_intensity
            storm_min_intensity: 0.05,
            // data: blizzard.json fog_mult_at_full
            fog_mult_at_full: 0.25,
            // data: blizzard.json ambient_chill_c_at_full
            ambient_chill_c_at_full: 12.0,
            // data: blizzard.json cold_rate_mult_at_full
            cold_rate_mult_at_full: 2.5,
            // data: blizzard.json zombie_notice_scale_at_full
            zombie_notice_scale_at_full: 0.35,
            // data: blizzard.json sprint_cost_mult_at_full
            sprint_cost_mult_at_full: 1.8,
        }
    }
}

impl BlizzardConfig {
    /// Loads `data/blizzard.json` via `paths::repo_path`.
    pub fn load() -> Result<Self, String> {
        let path = paths::repo_path("data/blizzard.json");
        Self::load_from_file(path)
    }

    /// Loads blizzard rules from an explicit JSON file path.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and validates blizzard rules from a JSON string.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self =
            serde_json::from_str(text).map_err(|e| format!("failed to parse blizzard JSON: {e}"))?;
        validate_unit(cfg.snow_intensity_threshold, "snow_intensity_threshold")?;
        validate_unit(cfg.storm_min_intensity, "storm_min_intensity")?;
        validate_unit(cfg.fog_mult_at_full, "fog_mult_at_full")?;
        validate_non_negative(cfg.ambient_chill_c_at_full, "ambient_chill_c_at_full")?;
        validate_min_one(cfg.cold_rate_mult_at_full, "cold_rate_mult_at_full")?;
        validate_unit(cfg.zombie_notice_scale_at_full, "zombie_notice_scale_at_full")?;
        validate_min_one(cfg.sprint_cost_mult_at_full, "sprint_cost_mult_at_full")?;
        Ok(cfg)
    }

    /// Returns the process-wide cached blizzard config from `data/blizzard.json` (or defaults on error).
    pub fn cached() -> &'static Self {
        static CONFIG: OnceLock<BlizzardConfig> = OnceLock::new();
        CONFIG.get_or_init(|| match Self::load() {
            Ok(cfg) => cfg,
            Err(e) => {
                log::warn!("data/blizzard.json: {e}; using defaults");
                Self::default()
            }
        })
    }
}

fn validate_unit(val: f32, name: &str) -> Result<(), String> {
    if !val.is_finite() || !(0.0..=1.0).contains(&val) {
        return Err(format!("invalid {name} in blizzard.json: {val}"));
    }
    Ok(())
}

fn validate_non_negative(val: f32, name: &str) -> Result<(), String> {
    if !val.is_finite() || val < 0.0 {
        return Err(format!("invalid {name} in blizzard.json: {val}"));
    }
    Ok(())
}

fn validate_min_one(val: f32, name: &str) -> Result<(), String> {
    if !val.is_finite() || val < 1.0 {
        return Err(format!("invalid {name} in blizzard.json: {val}"));
    }
    Ok(())
}
