//! Numbers for pen livestock and wire snares, loaded from `data/livestock.json`.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// One animal kind kept in a pen (chicken, goat, rabbit).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpeciesSpec {
    pub id: String,
    pub name: String,
    /// Items that count as feed for this animal.
    pub feed_items: Vec<String>,
    /// Days of feed one feed item gives.
    pub feed_days_per_item: f32,
    pub max_hp: f32,
    /// Health lost per day without feed.
    pub starve_hp_per_day: f32,
    /// Item made in the pen, or none (rabbits).
    pub product: Option<String>,
    /// Products per fed day.
    pub product_per_day: f32,
    /// Items made each time a product is finished.
    pub product_amount: u32,
    /// Chance per fed day that a newborn appears.
    pub breed_chance_per_day: f32,
}

/// Wire snare numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SnareConfig {
    /// Chance that one game hour catches an animal.
    pub catch_chance_per_hour: f32,
    /// A snare may only be placed this close to a bush.
    pub max_bush_distance_m: f32,
    /// Species id that a snare catches.
    pub catch_species: String,
}

/// Everything in `data/livestock.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivestockConfig {
    pub species: Vec<SpeciesSpec>,
    pub snare: SnareConfig,
}

impl LivestockConfig {
    /// Loads `data/livestock.json` from the repository path.
    pub fn from_repo() -> Result<Self, String> {
        Self::from_path(&paths::repo_path("data/livestock.json"))
    }

    /// Loads the config from a JSON file at `path`.
    pub fn from_path(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses the config from a JSON string.
    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("invalid livestock.json: {e}"))
    }

    /// Finds one species by id.
    pub fn species(&self, id: &str) -> Option<&SpeciesSpec> {
        self.species.iter().find(|s| s.id == id)
    }
}
