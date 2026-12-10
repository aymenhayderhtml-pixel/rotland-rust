//! Clothing tuning and item stats, loaded from `data/clothing.json`.
//!
//! The item entries here are the clothing numbers (slot, warmth, waterproofing,
//! bite/slash armor) for item ids that also exist in `data/items.json`.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

use super::slots::ClothingSlot;

/// How wet clothing gets and how fast it dries.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClothingWetnessConfig {
    /// Wetness (0..1) added per second in the rain.
    pub rain_soak_per_sec: f32,
    /// Wetness added per second while swimming in deep water.
    pub swim_soak_per_sec: f32,
    /// Wetness lost per second in dry air.
    pub dry_per_sec: f32,
    /// Wetness lost per second beside a lit fire.
    pub dry_near_fire_per_sec: f32,
    /// How much warmth a fully soaked layer loses (0..1).
    pub wet_warmth_loss: f32,
    /// Soak speed of the inner layers (torso, legs) under the outer ones.
    pub inner_layer_soak_mul: f32,
}

impl Default for ClothingWetnessConfig {
    fn default() -> Self {
        Self {
            rain_soak_per_sec: 0.012,   // data: clothing.json wetness.rainSoakPerSec
            swim_soak_per_sec: 0.35,    // data: clothing.json wetness.swimSoakPerSec
            dry_per_sec: 0.004,        // data: clothing.json wetness.dryPerSec
            dry_near_fire_per_sec: 0.08, // data: clothing.json wetness.dryNearFirePerSec
            wet_warmth_loss: 0.8,       // data: clothing.json wetness.wetWarmthLoss
            inner_layer_soak_mul: 0.25, // data: clothing.json wetness.innerLayerSoakMul
        }
    }
}

/// One wearable item's clothing numbers.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClothingItemDef {
    /// The layer it is worn on.
    pub slot: ClothingSlot,
    /// Warmth points (before wetness).
    #[serde(default)]
    pub warmth: f32,
    /// 0..1: share of rain and water the layer keeps out.
    #[serde(default)]
    pub waterproof: f32,
    /// 0..1: bite armor of this layer.
    #[serde(default)]
    pub bite_armor: f32,
    /// 0..1: slash armor of this layer.
    #[serde(default)]
    pub slash_armor: f32,
    /// Extra carry capacity this layer gives, kg (V10 S5).
    #[serde(default)]
    pub carry_kg: f32,
    /// Extra quick pouch slots this layer gives (V10 S5), capped by data/weight.json.
    #[serde(default)]
    pub quick_slots: usize,
}

/// Everything from `data/clothing.json`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClothingConfig {
    /// Warmth points that make full insulation (1.0).
    pub max_warmth: f32,
    /// Cap of the summed bite armor.
    pub max_bite_armor: f32,
    /// Cap of the summed slash armor.
    pub max_slash_armor: f32,
    /// Wound chance never drops below this share.
    pub min_wound_chance_mul: f32,
    pub wetness: ClothingWetnessConfig,
    /// Clothing stats by item id.
    pub items: BTreeMap<String, ClothingItemDef>,
}

impl Default for ClothingConfig {
    fn default() -> Self {
        Self {
            max_warmth: 60.0,           // data: clothing.json maxWarmth
            max_bite_armor: 0.55,       // data: clothing.json maxBiteArmor
            max_slash_armor: 0.6,       // data: clothing.json maxSlashArmor
            min_wound_chance_mul: 0.15, // data: clothing.json minWoundChanceMul
            wetness: ClothingWetnessConfig::default(),
            items: BTreeMap::new(),
        }
    }
}

impl ClothingConfig {
    /// Loads `data/clothing.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(&paths::repo_path("data/clothing.json"))
    }

    /// Reads a clothing JSON file at `path`.
    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&raw)
    }

    /// Parses clothing configuration from JSON text.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        serde_json::from_str(raw).map_err(|e| format!("invalid clothing.json: {e}"))
    }

    /// The clothing stats of an item id, if it is wearable.
    pub fn item(&self, item_id: &str) -> Option<&ClothingItemDef> {
        self.items.get(item_id)
    }

    /// True when the item id can be worn.
    pub fn is_clothing(&self, item_id: &str) -> bool {
        self.items.contains_key(item_id)
    }
}
