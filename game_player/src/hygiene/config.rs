//! Hygiene tuning, loaded from `data/hygiene.json`.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Everything from `data/hygiene.json`: dirty water, the gas mask and its filter.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct HygieneConfig {
    /// Chance that a gulp of dirty water causes food poisoning.
    pub dirty_water_sick_chance: f32,
    /// Item id of the portable water filter (a dirty drink is clean while it is carried).
    pub water_filter_item: String,
    /// Item id of the gas mask.
    pub gas_mask_item: String,
    /// Item id of a replacement mask filter.
    pub mask_filter_item: String,
    /// Filter life (0..1) lost per second while the mask is worn.
    pub filter_drain_per_sec: f32,
    /// Toxic health damage per second in the badlands with no working mask.
    pub badlands_damage_per_sec: f32,
    /// Share (0..1) of the toxic damage a worn mask with filter left blocks.
    pub mask_protection: f32,
}

impl Default for HygieneConfig {
    fn default() -> Self {
        Self {
            dirty_water_sick_chance: 0.45, // data: hygiene.json dirtyWaterSickChance
            water_filter_item: "water_filter".into(), // data: hygiene.json waterFilterItem
            gas_mask_item: "gas_mask".into(), // data: hygiene.json gasMaskItem
            mask_filter_item: "mask_filter".into(), // data: hygiene.json maskFilterItem
            filter_drain_per_sec: 0.0015, // data: hygiene.json filterDrainPerSec
            badlands_damage_per_sec: 0.8, // data: hygiene.json badlandsDamagePerSec
            mask_protection: 1.0, // data: hygiene.json maskProtection
        }
    }
}

impl HygieneConfig {
    /// Loads `data/hygiene.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(&paths::repo_path("data/hygiene.json"))
    }

    /// Reads a hygiene JSON file at `path`.
    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&raw)
    }

    /// Parses hygiene configuration from JSON text.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        serde_json::from_str(raw).map_err(|e| format!("invalid hygiene.json: {e}"))
    }
}
