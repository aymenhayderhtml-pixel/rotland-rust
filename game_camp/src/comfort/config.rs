//! Comfort rules from `data/comfort.json`: which things count, how much they add,
//! and what the Rested buff gives.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// One cozy thing category. A nearby model id, a lit fire or being under a roof
/// adds one count, and each count adds `points` (up to `maxCount` counts).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ComfortCategory {
    /// Short id ("fire", "bed", ...).
    pub id: String,
    /// Name shown in the HUD tooltip.
    pub label: String,
    /// Comfort points per count.
    pub points: u32,
    /// Most counts of this category that can add points.
    pub max_count: u32,
    /// Model or prop ids that count. A trailing `*` matches a prefix.
    pub prop_ids: Vec<String>,
    /// Being indoors (under a roof) counts as one.
    pub indoors: bool,
    /// A lit campfire nearby counts as one.
    pub fire_lit: bool,
}

impl Default for ComfortCategory {
    fn default() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            points: 1,   // data: comfort.json categories[].points
            max_count: 1, // data: comfort.json categories[].maxCount
            prop_ids: Vec::new(),
            indoors: false,
            fire_lit: false,
        }
    }
}

impl ComfortCategory {
    /// True when `model_id` belongs to this category (exact id, or a `prefix*`).
    pub fn matches(&self, model_id: &str) -> bool {
        self.prop_ids.iter().any(|m| matches_model(m, model_id))
    }
}

fn matches_model(pattern: &str, id: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => id.starts_with(prefix),
        None => id == pattern,
    }
}

/// What the Rested buff gives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ComfortBuff {
    /// How long the buff lasts after resting.
    pub minutes: f32,
    /// Stamina regen multiplier while rested.
    pub stamina_regen_mult: f32,
    /// Skill XP multiplier while rested.
    pub xp_mult: f32,
}

impl Default for ComfortBuff {
    fn default() -> Self {
        Self {
            minutes: 5.0,             // data: comfort.json buff.minutes
            stamina_regen_mult: 1.5,  // data: comfort.json buff.staminaRegenMult
            xp_mult: 1.25,            // data: comfort.json buff.xpMult
        }
    }
}

/// Everything in `data/comfort.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ComfortConfig {
    /// How near a thing must be to count (metres).
    pub radius_m: f32,
    /// The highest comfort score (the HUD shows `score / maxScore`).
    pub max_score: u32,
    /// Seconds of resting at a comfortable spot before the Rested buff starts.
    pub rest_seconds: f32,
    /// Moving faster than this (m/s) is not resting.
    pub rest_speed_mps: f32,
    /// What the Rested buff gives.
    pub buff: ComfortBuff,
    /// The cozy thing categories.
    pub categories: Vec<ComfortCategory>,
}

impl Default for ComfortConfig {
    fn default() -> Self {
        Self {
            radius_m: 10.0,    // data: comfort.json radiusM
            max_score: 15,     // data: comfort.json maxScore
            rest_seconds: 20.0, // data: comfort.json restSeconds
            rest_speed_mps: 0.4, // data: comfort.json restSpeedMps
            buff: ComfortBuff::default(),
            categories: Vec::new(),
        }
    }
}

impl ComfortConfig {
    /// Reads `data/comfort.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(paths::repo_path("data/comfort.json"))
    }

    /// Reads a comfort.json file at `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses comfort.json text and checks it.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| format!("comfort.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Rejects settings that would make the comfort rules meaningless.
    pub fn validate(&self) -> Result<(), String> {
        if !self.radius_m.is_finite() || self.radius_m <= 0.0 {
            return Err("comfort: radiusM must be above 0".into());
        }
        if self.max_score == 0 {
            return Err("comfort: maxScore must be above 0".into());
        }
        if !self.rest_seconds.is_finite() || self.rest_seconds <= 0.0 {
            return Err("comfort: restSeconds must be above 0".into());
        }
        if !self.rest_speed_mps.is_finite() || self.rest_speed_mps < 0.0 {
            return Err("comfort: restSpeedMps must be 0 or more".into());
        }
        let buff = &self.buff;
        if !buff.minutes.is_finite() || buff.minutes < 0.0 {
            return Err("comfort: buff.minutes must be 0 or more".into());
        }
        if !buff.stamina_regen_mult.is_finite() || buff.stamina_regen_mult < 1.0 {
            return Err("comfort: buff.staminaRegenMult must be 1 or more".into());
        }
        if !buff.xp_mult.is_finite() || buff.xp_mult < 1.0 {
            return Err("comfort: buff.xpMult must be 1 or more".into());
        }
        if self.categories.is_empty() {
            return Err("comfort: categories must not be empty".into());
        }
        for cat in &self.categories {
            if cat.id.is_empty() {
                return Err("comfort: every category needs an id".into());
            }
            if cat.max_count == 0 {
                return Err(format!("comfort: category '{}' maxCount must be above 0", cat.id));
            }
            if cat.points == 0 {
                return Err(format!("comfort: category '{}' points must be above 0", cat.id));
            }
            if cat.prop_ids.is_empty() && !cat.indoors && !cat.fire_lit {
                return Err(format!("comfort: category '{}' has nothing that counts", cat.id));
            }
        }
        Ok(())
    }

    /// The category with this id, if the data has it.
    pub fn category(&self, id: &str) -> Option<&ComfortCategory> {
        self.categories.iter().find(|c| c.id == id)
    }

    /// True when a nearby model id belongs to any category.
    pub fn matches_any(&self, model_id: &str) -> bool {
        self.categories.iter().any(|c| c.matches(model_id))
    }
}
