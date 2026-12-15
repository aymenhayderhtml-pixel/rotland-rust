//! Morale tuning loaded from `data/camp_morale.json` (V10 N3).

use std::collections::HashMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Morale points for each night event. `gain` and `loss` use the same fields;
/// `gain` adds points, `loss` takes them away.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoraleChanges {
    pub food_variety: f32,
    pub comfort: f32,
    pub bed: f32,
    pub night_won: f32,
    pub hunger: f32,
    pub death: f32,
    pub raid: f32,
    pub no_bed: f32,
}

/// Job and guard multipliers of one profession.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ProfessionMult {
    pub work: f32,
    pub guard: f32,
}

impl Default for ProfessionMult {
    fn default() -> Self {
        Self { work: 1.0, guard: 1.0 }
    }
}

/// One camp member trait (for example "brave" or "lazy").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TraitDef {
    pub id: String,
    pub name: String,
    pub work_mult: f32,
    pub guard_mult: f32,
    /// Morale added (or taken, when negative) every night.
    pub morale_per_night: f32,
    /// Added to the chance of dying for good when downed and not helped.
    pub downed_death_bonus: f32,
}

/// Shape of `data/camp_morale.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoraleConfig {
    pub start: f32,
    pub max: f32,
    pub food_kinds_needed: u32,
    pub gain: MoraleChanges,
    pub loss: MoraleChanges,
    pub low_below: f32,
    pub high_above: f32,
    pub low_work_mult: f32,
    pub high_work_bonus: f32,
    pub leave_below: f32,
    pub leave_chance: f32,
    pub downed_death_chance: f32,
    /// Seconds a downed member waits for help before the death roll (V10 P3 RG).
    pub downed_seconds: f32,
    /// Seconds between one member being downed and the next during a breached night attack.
    pub downed_every_seconds: f32,
    pub traits_min: usize,
    pub traits_max: usize,
    pub professions: HashMap<String, ProfessionMult>,
    pub traits: Vec<TraitDef>,
}

impl MoraleConfig {
    /// Reads `data/camp_morale.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(paths::repo_path("data/camp_morale.json"))
    }

    /// Reads a camp_morale.json file at `path`.
    pub fn load(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses camp_morale.json text and checks it.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| format!("camp_morale.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Rejects settings that would break the morale rules.
    pub fn validate(&self) -> Result<(), String> {
        if self.max <= 0.0 || !(0.0..=self.max).contains(&self.start) {
            return Err("camp_morale.json: start must be 0..max and max above 0".into());
        }
        if self.low_below > self.high_above {
            return Err("camp_morale.json: lowBelow must not exceed highAbove".into());
        }
        for chance in [self.leave_chance, self.downed_death_chance] {
            if !(0.0..=1.0).contains(&chance) {
                return Err("camp_morale.json: chances must be 0..1".into());
            }
        }
        if self.traits_min > self.traits_max || self.traits_max > self.traits.len() {
            return Err("camp_morale.json: traitsMin/traitsMax do not fit the trait list".into());
        }
        if self.downed_seconds <= 0.0 || self.downed_every_seconds <= 0.0 {
            return Err("camp_morale.json: downedSeconds and downedEverySeconds must be above 0".into());
        }
        for (i, t) in self.traits.iter().enumerate() {
            if self.traits[..i].iter().any(|o| o.id == t.id) {
                return Err(format!("camp_morale.json: duplicate trait {}", t.id));
            }
        }
        Ok(())
    }

    /// The trait with this id, if the data has it.
    pub fn trait_def(&self, id: &str) -> Option<&TraitDef> {
        self.traits.iter().find(|t| t.id == id)
    }

    /// Multipliers of a profession, or 1.0 for an unknown one.
    pub fn profession(&self, id: &str) -> ProfessionMult {
        self.professions.get(id).copied().unwrap_or_default()
    }
}
