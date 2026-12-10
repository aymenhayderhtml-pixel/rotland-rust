//! The data files: `data/professions.json` and `data/traits.json`.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

fn one() -> f32 {
    1.0
}

fn one_u32() -> u32 {
    1
}

fn default_starting_points() -> i32 {
    // data: professions.json starting_points
    2
}

fn default_max_traits() -> usize {
    // data: professions.json maxTraits
    3
}

/// One item in a profession's starting kit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KitEntry {
    pub id: String,
    #[serde(default = "one_u32")]
    pub count: u32,
}

/// One profession: its name, starting kit, starting cash and skill boost (XP).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfessionDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub blurb: String,
    /// Skill id -> XP given at the start (levels are worked out by the skill system).
    #[serde(default)]
    pub skill_xp: BTreeMap<String, f32>,
    #[serde(default)]
    pub kit: Vec<KitEntry>,
    #[serde(default)]
    pub dollars: i32,
}

/// The whole of `data/professions.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfessionsData {
    #[serde(default = "default_starting_points")]
    pub starting_points: i32,
    #[serde(default = "default_max_traits")]
    pub max_traits: usize,
    #[serde(default)]
    pub professions: Vec<ProfessionDef>,
}

impl Default for ProfessionsData {
    fn default() -> Self {
        Self {
            starting_points: default_starting_points(),
            max_traits: default_max_traits(),
            professions: Vec::new(),
        }
    }
}

impl ProfessionsData {
    /// Loads `data/professions.json` from the repository.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(paths::repo_path("data/professions.json"))
    }

    /// Reads a professions JSON file at `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses professions JSON text.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let data: Self = serde_json::from_str(raw).map_err(|e| format!("professions.json: {e}"))?;
        data.validate()?;
        Ok(data)
    }

    /// Rejects a file the game could not use (no professions, a bad points rule).
    pub fn validate(&self) -> Result<(), String> {
        if self.professions.is_empty() {
            return Err("professions.json: no professions".to_string());
        }
        if self.max_traits == 0 {
            return Err("professions.json: maxTraits must be at least 1".to_string());
        }
        if self.starting_points < 0 {
            return Err("professions.json: startingPoints must be 0 or more".to_string());
        }
        Ok(())
    }

    /// Finds a profession by id.
    pub fn profession(&self, id: &str) -> Option<&ProfessionDef> {
        self.professions.iter().find(|p| p.id == id)
    }

    /// The first profession (the screen starts on it).
    pub fn first_profession(&self) -> Option<&ProfessionDef> {
        self.professions.first()
    }
}

/// What one trait changes. Multipliers default to 1.0 (no change) and bonuses to 0.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TraitEffects {
    pub move_speed_mul: f32,
    pub xp_mul: f32,
    pub max_health_mul: f32,
    pub loot_mul: f32,
    /// Extra sight in the dark, 0..1 (adds up).
    pub night_sight: f32,
    /// Extra carry weight in kg (adds up).
    pub carry_bonus_kg: f32,
    /// Stamina regen multiplier (multiplies).
    pub stamina_mul: f32,
    /// Noise the player makes, multiplies how far zombies notice (multiplies).
    pub noise_mul: f32,
}

impl Default for TraitEffects {
    fn default() -> Self {
        Self {
            move_speed_mul: one(),
            xp_mul: one(),
            max_health_mul: one(),
            loot_mul: one(),
            night_sight: 0.0,
            carry_bonus_kg: 0.0,
            stamina_mul: one(),
            noise_mul: one(),
        }
    }
}

impl TraitEffects {
    /// All the chosen traits together: multipliers multiply, bonuses add.
    pub fn combined(list: &[TraitEffects]) -> Self {
        let mut out = Self::default();
        for e in list {
            out.move_speed_mul *= e.move_speed_mul;
            out.xp_mul *= e.xp_mul;
            out.max_health_mul *= e.max_health_mul;
            out.loot_mul *= e.loot_mul;
            out.stamina_mul *= e.stamina_mul;
            out.noise_mul *= e.noise_mul;
            out.night_sight += e.night_sight;
            out.carry_bonus_kg += e.carry_bonus_kg;
        }
        out
    }
}

/// One trait: a good one costs points, a bad one gives points back (negative cost).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TraitDef {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub desc: String,
    /// Points it costs. Negative for a bad trait (it gives points).
    #[serde(default)]
    pub cost: i32,
    #[serde(default)]
    pub effects: TraitEffects,
}

/// The whole of `data/traits.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TraitsData {
    #[serde(default)]
    pub traits: Vec<TraitDef>,
}

impl TraitsData {
    /// Loads `data/traits.json` from the repository.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(paths::repo_path("data/traits.json"))
    }

    /// Reads a traits JSON file at `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses traits JSON text.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let data: Self = serde_json::from_str(raw).map_err(|e| format!("traits.json: {e}"))?;
        if data.traits.is_empty() {
            return Err("traits.json: no traits".to_string());
        }
        Ok(data)
    }

    /// Finds a trait by id.
    pub fn trait_by_id(&self, id: &str) -> Option<&TraitDef> {
        self.traits.iter().find(|t| t.id == id)
    }
}
