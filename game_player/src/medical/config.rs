//! Tuning for medical conditions and cures, loaded from `data/medical.json`.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::state::ConditionKind;

/// Bleeding: health drains over time until the wound is bandaged.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BleedingConfig {
    /// Health lost per second at full severity.
    pub hp_drain_per_sec: f32,
    /// Chance a zombie hit starts a bleed.
    pub bite_chance: f32,
    /// Severity added by one bite.
    pub bite_severity: f32,
    /// Extra severity per point of bite damage.
    pub severity_per_damage: f32,
}

impl Default for BleedingConfig {
    fn default() -> Self {
        Self {
            hp_drain_per_sec: 1.2,     // data: medical.json bleeding.hpDrainPerSec
            bite_chance: 0.35,         // data: medical.json bleeding.biteChance
            bite_severity: 0.5,        // data: medical.json bleeding.biteSeverity
            severity_per_damage: 0.01, // data: medical.json bleeding.severityPerDamage
        }
    }
}

/// Fracture: a limp after a hard fall until a splint is used.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FractureConfig {
    /// Walk speed multiplier at full severity.
    pub move_speed_multiplier: f32,
    /// Chance of a fracture at the worst fall speed.
    pub fall_chance: f32,
    /// Falls slower than this never break a bone.
    pub min_impact_speed: f32,
    /// Fall speed at which the fracture chance is at its maximum.
    pub full_impact_speed: f32,
    /// Least severity a fracture can have.
    pub severity_floor: f32,
}

impl Default for FractureConfig {
    fn default() -> Self {
        Self {
            move_speed_multiplier: 0.6, // data: medical.json fracture.moveSpeedMultiplier
            fall_chance: 0.6,           // data: medical.json fracture.fallChance
            min_impact_speed: 12.0,     // data: medical.json fracture.minImpactSpeed
            full_impact_speed: 24.0,    // data: medical.json fracture.fullImpactSpeed
            severity_floor: 0.3,        // data: medical.json fracture.severityFloor
        }
    }
}

/// Infection: grows over time and lowers the maximum health until treated.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct InfectionConfig {
    /// Severity gained per second (1.0 = fully infected).
    pub growth_per_sec: f32,
    /// Share of maximum health lost at full infection.
    pub max_hp_drop_fraction: f32,
    /// Chance a zombie hit infects.
    pub bite_chance: f32,
    /// Severity added by one bite.
    pub bite_severity: f32,
    /// Extra severity per point of bite damage.
    pub severity_per_damage: f32,
}

impl Default for InfectionConfig {
    fn default() -> Self {
        Self {
            growth_per_sec: 0.01,       // data: medical.json infection.growthPerSec
            max_hp_drop_fraction: 0.3,  // data: medical.json infection.maxHpDropFraction
            bite_chance: 0.2,           // data: medical.json infection.biteChance
            bite_severity: 0.4,         // data: medical.json infection.biteSeverity
            severity_per_damage: 0.005, // data: medical.json infection.severityPerDamage
        }
    }
}

/// Food poisoning: vomits hunger and thirst away for a while after risky food.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct FoodPoisoningConfig {
    /// How long one poisoning lasts.
    pub duration_sec: f32,
    /// Seconds between two vomits.
    pub vomit_interval_sec: f32,
    /// Hunger lost per vomit.
    pub vomit_hunger: f32,
    /// Thirst lost per vomit.
    pub vomit_thirst: f32,
    /// Chance of poisoning from a raw food item.
    pub raw_chance: f32,
    /// Chance of poisoning from a spoiled food item.
    pub spoiled_chance: f32,
    /// Item ids treated as raw food.
    pub raw_items: Vec<String>,
    /// Item ids treated as spoiled food.
    pub spoiled_items: Vec<String>,
}

impl Default for FoodPoisoningConfig {
    fn default() -> Self {
        Self {
            duration_sec: 60.0,       // data: medical.json foodPoisoning.durationSec
            vomit_interval_sec: 12.0, // data: medical.json foodPoisoning.vomitIntervalSec
            vomit_hunger: 15.0,       // data: medical.json foodPoisoning.vomitHunger
            vomit_thirst: 10.0,       // data: medical.json foodPoisoning.vomitThirst
            raw_chance: 0.5,          // data: medical.json foodPoisoning.rawChance
            spoiled_chance: 0.85,     // data: medical.json foodPoisoning.spoiledChance
            raw_items: Vec::new(),
            spoiled_items: Vec::new(),
        }
    }
}

impl FoodPoisoningConfig {
    /// True when `item_id` is listed as raw food.
    pub fn is_raw(&self, item_id: &str) -> bool {
        self.raw_items.iter().any(|id| id.as_str() == item_id)
    }

    /// True when `item_id` is listed as spoiled food.
    pub fn is_spoiled(&self, item_id: &str) -> bool {
        self.spoiled_items.iter().any(|id| id.as_str() == item_id)
    }
}

/// One item that treats medical conditions.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CureDef {
    /// Item id in `data/items.json`.
    pub item: String,
    /// Conditions this item clears.
    pub treats: Vec<ConditionKind>,
    /// Seconds of fracture pain relief (splint-like effect of painkillers).
    pub pain_relief_sec: f32,
}

/// Everything from `data/medical.json`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MedicalConfig {
    pub bleeding: BleedingConfig,
    pub fracture: FractureConfig,
    pub infection: InfectionConfig,
    pub food_poisoning: FoodPoisoningConfig,
    pub cures: Vec<CureDef>,
}

impl MedicalConfig {
    /// Loads `data/medical.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(&paths::repo_path("data/medical.json"))
    }

    /// Reads a medical JSON file at `path`.
    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&raw)
    }

    /// Parses medical configuration from JSON text.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        serde_json::from_str(raw).map_err(|e| format!("invalid medical.json: {e}"))
    }

    /// The cure for an item id, if that item treats anything.
    pub fn cure_for(&self, item_id: &str) -> Option<&CureDef> {
        self.cures.iter().find(|c| c.item == item_id)
    }
}
