//! What the new game screen picks and how it is turned into a start plan.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::config::{ProfessionsData, TraitEffects, TraitsData};

fn one() -> f32 {
    1.0
}

fn default_season() -> String {
    "spring".to_string()
}

fn default_difficulty() -> String {
    "normal".to_string()
}

/// The sandbox sliders, on top of a difficulty preset.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sandbox {
    /// Zombie count multiplier on the preset (0.5 = half, 2 = twice).
    #[serde(default = "one")]
    pub zombie_amount: f32,
    /// Loot multiplier on the preset.
    #[serde(default = "one")]
    pub loot_amount: f32,
    /// Real minutes per in-game hour (1 = the normal day length).
    #[serde(default = "one")]
    pub day_length_min: f32,
    /// The season the world starts in (`spring`, `summer`, `autumn`, `winter`).
    #[serde(default = "default_season")]
    pub season: String,
    /// The difficulty preset id from `data/difficulty.json`.
    #[serde(default = "default_difficulty")]
    pub difficulty: String,
}

impl Default for Sandbox {
    fn default() -> Self {
        Self {
            zombie_amount: 1.0,
            loot_amount: 1.0,
            day_length_min: 1.0,
            season: default_season(),
            difficulty: default_difficulty(),
        }
    }
}

impl Sandbox {
    /// Clamps every slider to what the game supports.
    pub fn clamped(&self) -> Self {
        Self {
            zombie_amount: self.zombie_amount.clamp(0.5, 2.0),
            loot_amount: self.loot_amount.clamp(0.5, 2.0),
            day_length_min: self.day_length_min.clamp(0.5, 4.0),
            season: self.season.clone(),
            difficulty: self.difficulty.clone(),
        }
    }
}

/// The profession, the traits (up to `maxTraits`) and the sandbox options.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewGameSetup {
    #[serde(default)]
    pub profession: String,
    #[serde(default)]
    pub traits: Vec<String>,
    #[serde(default)]
    pub sandbox: Sandbox,
}

impl NewGameSetup {
    /// A fresh setup on the first profession.
    pub fn fresh(data: &ProfessionsData) -> Self {
        Self {
            profession: data
                .first_profession()
                .map(|p| p.id.clone())
                .unwrap_or_default(),
            ..Self::default()
        }
    }

    /// True when the trait is picked.
    pub fn has_trait(&self, id: &str) -> bool {
        self.traits.iter().any(|t| t == id)
    }

    /// Points spent by the picked traits (bad traits are negative, so they give points).
    pub fn trait_cost(&self, traits: &TraitsData) -> i32 {
        self.traits
            .iter()
            .filter_map(|id| traits.trait_by_id(id))
            .map(|t| t.cost)
            .sum()
    }

    /// Points still free to spend (may be negative if a bad save was edited).
    pub fn points_left(&self, data: &ProfessionsData, traits: &TraitsData) -> i32 {
        data.starting_points - self.trait_cost(traits)
    }

    /// True when the player may pick this trait now (or drop it if it is already picked).
    pub fn can_toggle(&self, id: &str, data: &ProfessionsData, traits: &TraitsData) -> bool {
        if self.has_trait(id) {
            return true;
        }
        if self.traits.len() >= data.max_traits {
            return false;
        }
        match traits.trait_by_id(id) {
            Some(t) => t.cost <= self.points_left(data, traits),
            None => false,
        }
    }

    /// Picks or drops a trait. Returns true when it changed.
    pub fn toggle_trait(&mut self, id: &str, data: &ProfessionsData, traits: &TraitsData) -> bool {
        if self.has_trait(id) {
            self.traits.retain(|t| t != id);
            return true;
        }
        if !self.can_toggle(id, data, traits) {
            return false;
        }
        self.traits.push(id.to_string());
        true
    }

    /// Checks the setup before a world starts.
    pub fn validate(&self, data: &ProfessionsData, traits: &TraitsData) -> Result<(), String> {
        if data.profession(&self.profession).is_none() {
            return Err(format!("unknown profession '{}'", self.profession));
        }
        if self.traits.len() > data.max_traits {
            return Err(format!(
                "too many traits ({} picked, {} allowed)",
                self.traits.len(),
                data.max_traits
            ));
        }
        let unique: BTreeSet<&String> = self.traits.iter().collect();
        if unique.len() != self.traits.len() {
            return Err("the same trait is picked twice".to_string());
        }
        for id in &self.traits {
            if traits.trait_by_id(id).is_none() {
                return Err(format!("unknown trait '{id}'"));
            }
        }
        if self.points_left(data, traits) < 0 {
            return Err("not enough points for the picked traits".to_string());
        }
        Ok(())
    }

    /// Save value for the `profession` key.
    pub fn to_save(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }

    /// Reads a saved setup; broken data gives the default.
    pub fn from_save(value: &serde_json::Value) -> Self {
        serde_json::from_value(value.clone()).unwrap_or_default()
    }
}

/// Everything a new world needs from the setup screen.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StartPlan {
    /// Items and counts added to the starting bag.
    pub kit: Vec<(String, u32)>,
    /// Starting cash.
    pub dollars: i32,
    /// Skill id and XP given at the start.
    pub skill_xp: Vec<(String, f32)>,
    /// All the picked traits' effects together.
    pub effects: TraitEffects,
}

/// Works out the kit, cash, skill boost and trait effects of a setup.
pub fn start_plan(
    data: &ProfessionsData,
    traits: &TraitsData,
    setup: &NewGameSetup,
) -> Result<StartPlan, String> {
    setup.validate(data, traits)?;
    let profession = data
        .profession(&setup.profession)
        .ok_or_else(|| format!("unknown profession '{}'", setup.profession))?;
    let picked: Vec<TraitEffects> = setup
        .traits
        .iter()
        .filter_map(|id| traits.trait_by_id(id))
        .map(|t| t.effects.clone())
        .collect();
    Ok(StartPlan {
        kit: profession
            .kit
            .iter()
            .map(|k| (k.id.clone(), k.count))
            .collect(),
        dollars: profession.dollars,
        skill_xp: profession
            .skill_xp
            .iter()
            .map(|(id, xp)| (id.clone(), *xp))
            .collect(),
        effects: TraitEffects::combined(&picked),
    })
}
