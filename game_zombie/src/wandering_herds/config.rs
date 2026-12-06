//! Configuration for R80 wandering mega-herds, loaded from `data/mega_herds.json`.

use std::error::Error;
use std::path::Path;

use serde::Deserialize;

/// Weighted zombie kind entry inside `mega_herds.json`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TypeWeight {
    pub id: String,
    pub weight: f32,
}

/// All tuning numbers and warning text templates for wandering mega-herds.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MegaHerdConfig {
    #[serde(rename = "_why", default)]
    pub why: Option<String>,
    pub herd_count: usize,
    pub size_min: u32,
    pub size_max: u32,
    pub speed_min_mps: f32,
    pub speed_max_mps: f32,
    pub lure_speed_multiplier: f32,
    pub chase_speed_mps: f32,
    pub min_dist_from_camp_m: f32,
    pub camp_safe_padding_m: f32,
    pub min_dist_from_start_m: f32,
    pub min_spacing_between_herds_m: f32,
    pub coarse_step_seconds: f32,
    pub node_spacing_m: f32,
    pub junction_merge_m: f32,
    pub waypoint_arrive_m: f32,
    pub active_radius_m: f32,
    pub despawn_radius_m: f32,
    pub column_per_zombie_m: f32,
    pub spread_m: f32,
    pub noise_hear_multiplier: f32,
    pub noise_max_lure_dist_m: f32,
    pub noise_min_radius_m: f32,
    pub noise_min_heat: f32,
    pub noise_lure_duration_s: f32,
    pub lure_arrive_m: f32,
    pub warning_radius_m: f32,
    pub warning_cooldown_s: f32,
    pub warning_text: String,
    pub hud_banner_text: String,
    pub map_label_text: String,
    pub type_mix: Vec<TypeWeight>,
}

impl MegaHerdConfig {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn load(path: &Path) -> Result<Self, Box<dyn Error>> {
        let text = std::fs::read_to_string(path)?;
        Ok(Self::from_json(&text)?)
    }

    pub fn load_default() -> Result<Self, Box<dyn Error>> {
        Self::load(&paths::repo_path("data/mega_herds.json"))
    }

    fn validate(&self) -> Result<(), String> {
        if self.size_min == 0 || self.size_max < self.size_min {
            return Err("mega_herds: sizeMin/sizeMax invalid".into());
        }
        if self.speed_min_mps <= 0.0 || self.speed_max_mps < self.speed_min_mps {
            return Err("mega_herds: speedMinMps/speedMaxMps invalid".into());
        }
        if self.coarse_step_seconds <= 0.0 || self.node_spacing_m <= 0.0 {
            return Err("mega_herds: coarseStepSeconds and nodeSpacingM must be > 0".into());
        }
        if self.active_radius_m <= 0.0 || self.despawn_radius_m <= self.active_radius_m {
            return Err("mega_herds: despawnRadiusM must exceed activeRadiusM for hysteresis".into());
        }
        if self.type_mix.is_empty() || self.type_mix.iter().all(|t| t.weight <= 0.0) {
            return Err("mega_herds: typeMix must have at least one positive weight".into());
        }
        Ok(())
    }

    /// Picks a zombie kind id using a unit roll in `[0, 1)`.
    pub fn pick_kind(&self, roll: f32) -> &str {
        let total: f32 = self.type_mix.iter().map(|t| t.weight.max(0.0)).sum();
        if total <= 0.0 {
            return "walker";
        }
        let mut target = roll.clamp(0.0, 0.999_999) * total;
        for entry in &self.type_mix {
            let w = entry.weight.max(0.0);
            if target <= w {
                return entry.id.as_str();
            }
            target -= w;
        }
        self.type_mix.last().map_or("walker", |e| e.id.as_str())
    }

    pub fn format_warning(&self, count: u32, dir: &str) -> String {
        self.warning_text
            .replace("{count}", &count.to_string())
            .replace("{dir}", dir)
    }

    pub fn format_hud_banner(&self, count: u32) -> String {
        self.hud_banner_text.replace("{count}", &count.to_string())
    }

    pub fn format_map_label(&self, count: u32) -> String {
        self.map_label_text.replace("{count}", &count.to_string())
    }
}
