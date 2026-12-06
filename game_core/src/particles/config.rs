//! Particle presets and per-quality budgets from `data/particles.json` (R85).

use std::collections::BTreeMap;

use serde::Deserialize;

/// One particle kind: how many (burst) or how fast (`rate`, per second) it spawns, how it
/// moves and how its colour and size change over its life.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PresetDef {
    #[serde(default)]
    pub count: u32,
    #[serde(default)]
    pub rate: f32,
    pub life_sec: [f32; 2],
    pub size_m: [f32; 2],
    pub size_end: f32,
    pub speed: [f32; 2],
    pub spread_deg: f32,
    pub gravity: f32,
    pub drag: f32,
    pub additive: bool,
    pub color_start: [f32; 4],
    pub color_end: [f32; 4],
}

/// Particle budgets per graphics preset.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct Budgets {
    pub low: usize,
    pub medium: usize,
    pub high: usize,
}

/// All particle settings.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParticleConfig {
    pub version: u32,
    pub budgets: Budgets,
    /// Surfaces whose normal has at least this much up (y) get ground dust, the rest wall dust.
    pub ground_normal_min_y: f32,
    pub presets: BTreeMap<String, PresetDef>,
}

impl ParticleConfig {
    /// Parses the JSON text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("particles.json: {e}"))
    }

    /// Loads `data/particles.json` from the repository.
    pub fn load() -> Result<Self, String> {
        let path = paths::repo_path("data/particles.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// The preset named `name`, if it exists.
    pub fn preset(&self, name: &str) -> Option<&PresetDef> {
        self.presets.get(name)
    }

    /// Particle cap for a graphics preset name (`low`, `medium` or `high`; other names use medium).
    pub fn budget_for(&self, quality: &str) -> usize {
        match quality {
            "low" => self.budgets.low,
            "high" => self.budgets.high,
            _ => self.budgets.medium,
        }
    }
}
