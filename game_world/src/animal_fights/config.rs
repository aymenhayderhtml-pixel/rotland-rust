//! Numbers for animal-vs-zombie fights, from `data/animal_fights.json`.

use std::collections::HashMap;
use std::path::Path;

use serde::Deserialize;

fn default_check_interval() -> f32 {
    0.5
}
fn default_near_player_radius() -> f32 {
    60.0
}
fn default_zombie_attack_range() -> f32 {
    1.8
}
fn default_zombie_damage() -> f32 {
    6.0
}
fn default_zombie_knockback() -> f32 {
    1.5
}
fn default_max_zombie_hits() -> usize {
    2
}
fn default_flee_radius() -> f32 {
    14.0
}
fn default_predator_range() -> f32 {
    2.0
}
fn default_predator_damage() -> f32 {
    10.0
}
fn default_predator_knockback() -> f32 {
    2.0
}

/// One predator species: how far it bites a zombie and how hard.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PredatorData {
    #[serde(default = "default_predator_range")]
    pub range: f32,
    /// Damage per check (every `check_interval` seconds).
    #[serde(default = "default_predator_damage")]
    pub damage: f32,
    #[serde(default = "default_predator_knockback")]
    pub knockback: f32,
}

/// Root data shape of `data/animal_fights.json`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnimalFightsConfig {
    /// Seconds between pair checks (the pass does nothing in between).
    #[serde(default = "default_check_interval")]
    pub check_interval: f32,
    /// Animals and zombies farther than this from the player are ignored.
    #[serde(default = "default_near_player_radius")]
    pub near_player_radius: f32,
    /// How close a zombie must be to bite an animal.
    #[serde(default = "default_zombie_attack_range")]
    pub zombie_attack_range: f32,
    /// Damage per check (every `check_interval` seconds).
    #[serde(default = "default_zombie_damage")]
    pub zombie_damage: f32,
    #[serde(default = "default_zombie_knockback")]
    pub zombie_knockback: f32,
    /// One animal can only be bitten this many times per check (stops a pile deleting it).
    #[serde(default = "default_max_zombie_hits")]
    pub max_zombie_hits_per_animal: usize,
    /// Prey starts running when a zombie is this close.
    #[serde(default = "default_flee_radius")]
    pub flee_radius: f32,
    /// Species that bite zombies, by species id.
    #[serde(default)]
    pub predators: HashMap<String, PredatorData>,
    /// Species that run from zombies, by species id.
    #[serde(default)]
    pub prey: Vec<String>,
}

impl AnimalFightsConfig {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let data: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        data.validate()?;
        Ok(data)
    }

    pub fn from_file(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("Could not open {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    pub fn from_repo() -> Result<Self, String> {
        Self::from_file(&paths::repo_path("data/animal_fights.json"))
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.check_interval <= 0.0
            || self.near_player_radius <= 0.0
            || self.zombie_attack_range <= 0.0
            || self.zombie_damage <= 0.0
            || self.zombie_knockback < 0.0
            || self.max_zombie_hits_per_animal == 0
            || self.flee_radius < 0.0
        {
            return Err("animal_fights.json has a value out of range".into());
        }
        for (id, p) in &self.predators {
            if p.range <= 0.0 || p.damage <= 0.0 || p.knockback < 0.0 {
                return Err(format!(
                    "animal_fights.json predator '{id}' has a value out of range"
                ));
            }
        }
        Ok(())
    }
}
