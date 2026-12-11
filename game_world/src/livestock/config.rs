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
    /// Item the player gets for a caught animal.
    #[serde(default = "default_catch_item")]
    pub catch_item: String,
}

fn default_catch_item() -> String {
    "raw_meat".to_string()
}

/// How many wild animals of one species spawn near the farms and forest edges.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WildSpawn {
    pub species: String,
    pub count: u32,
}

/// Wild animal roaming numbers.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WildConfig {
    pub spawns: Vec<WildSpawn>,
    /// Wild animals wander within this distance of where they spawned.
    pub wander_radius_m: f32,
    /// Walking speed while wandering, metres per second.
    pub wander_speed_mps: f32,
    /// Height of one hop, metres.
    pub hop_height_m: f32,
    /// Seconds for one hop.
    pub hop_period_s: f32,
    /// Food in hand lures a wild animal within this distance.
    pub lure_range_m: f32,
}

/// Everything in `data/livestock.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivestockConfig {
    pub species: Vec<SpeciesSpec>,
    pub snare: SnareConfig,
    #[serde(default = "default_wild")]
    pub wild: WildConfig,
}

fn default_wild() -> WildConfig {
    WildConfig {
        spawns: Vec::new(),
        wander_radius_m: 6.0,
        wander_speed_mps: 0.8,
        hop_height_m: 0.12,
        hop_period_s: 0.6,
        lure_range_m: 4.0,
    }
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
