//! Carry weight numbers from `data/weight.json` (V10 S5).

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

/// The speed steps taken when the bag is over the carry limit.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WeightSteps {
    /// Ratio (carried / limit) where the walk slows down and the sprint stops.
    pub slow_at_ratio: f32,
    /// Walk speed multiplier in the slow band.
    pub slow_speed_mul: f32,
    /// Ratio where the player is down to a crawl.
    pub crawl_at_ratio: f32,
    /// Walk speed multiplier in the crawl band.
    pub crawl_speed_mul: f32,
    /// The bag's real cap as a multiple of the carry limit, so being over it is possible.
    pub hard_cap_mul: f32,
}

impl Default for WeightSteps {
    fn default() -> Self {
        Self {
            slow_at_ratio: 1.0,    // data: weight.json steps.slowAtRatio
            slow_speed_mul: 0.7,   // data: weight.json steps.slowSpeedMul
            crawl_at_ratio: 1.35,  // data: weight.json steps.crawlAtRatio
            crawl_speed_mul: 0.35, // data: weight.json steps.crawlSpeedMul
            hard_cap_mul: 1.6,     // data: weight.json steps.hardCapMul
        }
    }
}

/// Everything from `data/weight.json`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WeightConfig {
    /// Carry limit with nothing worn, in kg.
    pub base_kg: f32,
    /// Default weight per item category, for items with no weight of their own.
    pub category_kg: BTreeMap<String, f32>,
    /// Carry bonus of backpack items by item id, in kg.
    pub pack_kg: BTreeMap<String, f32>,
    /// Quick pouch slots of backpack items by item id.
    pub pack_quick_slots: BTreeMap<String, usize>,
    /// Most quick pouch slots any gear can give.
    pub max_quick_slots: usize,
    /// The skill that stands in for strength and adds carry capacity.
    pub strength_skill: String,
    /// Extra carry capacity per level of that skill, in kg.
    pub strength_kg_per_level: f32,
    /// What happens when the bag is over the limit.
    pub steps: WeightSteps,
}

impl Default for WeightConfig {
    fn default() -> Self {
        Self {
            base_kg: 30.0, // data: weight.json baseKg
            category_kg: BTreeMap::new(),
            pack_kg: BTreeMap::new(),
            pack_quick_slots: BTreeMap::new(),
            max_quick_slots: 4, // data: weight.json maxQuickSlots
            strength_skill: "agility".to_string(), // data: weight.json strengthSkill
            strength_kg_per_level: 0.5, // data: weight.json strengthKgPerLevel
            steps: WeightSteps::default(),
        }
    }
}

impl WeightConfig {
    /// Loads `data/weight.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(&paths::repo_path("data/weight.json"))
    }

    /// Reads a weight JSON file at `path`.
    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&raw)
    }

    /// Parses and checks weight configuration from JSON text.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        let cfg: Self =
            serde_json::from_str(raw).map_err(|e| format!("invalid weight.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// The default weight of an item category, or 0 when the category is not listed.
    pub fn category_default(&self, category: &str) -> f32 {
        self.category_kg.get(category).copied().unwrap_or(0.0)
    }

    /// Rejects numbers that would make the carry rule nonsense.
    pub fn validate(&self) -> Result<(), String> {
        if self.base_kg <= 0.0 {
            return Err(format!(
                "weight.json baseKg must be above 0, got {}",
                self.base_kg
            ));
        }
        for (name, kg) in self.category_kg.iter().chain(self.pack_kg.iter()) {
            if !kg.is_finite() || *kg < 0.0 {
                return Err(format!(
                    "weight.json weight of `{name}` must be 0 or more, got {kg}"
                ));
            }
        }
        if !self.strength_kg_per_level.is_finite() || self.strength_kg_per_level < 0.0 {
            return Err(format!(
                "weight.json strengthKgPerLevel must be 0 or more, got {}",
                self.strength_kg_per_level
            ));
        }
        let steps = &self.steps;
        if steps.slow_at_ratio <= 0.0 {
            return Err("weight.json steps.slowAtRatio must be above 0".to_string());
        }
        if steps.crawl_at_ratio < steps.slow_at_ratio {
            return Err("weight.json steps.crawlAtRatio must not be below slowAtRatio".to_string());
        }
        for (name, mul) in [
            ("slowSpeedMul", steps.slow_speed_mul),
            ("crawlSpeedMul", steps.crawl_speed_mul),
        ] {
            if !(0.0..=1.0).contains(&mul) || mul <= 0.0 {
                return Err(format!(
                    "weight.json steps.{name} must be in (0, 1], got {mul}"
                ));
            }
        }
        if steps.crawl_speed_mul > steps.slow_speed_mul {
            return Err(
                "weight.json steps.crawlSpeedMul must not be above slowSpeedMul".to_string(),
            );
        }
        if steps.hard_cap_mul < steps.crawl_at_ratio {
            return Err("weight.json steps.hardCapMul must not be below crawlAtRatio".to_string());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bad_steps_are_rejected() {
        let text = r#"{ "baseKg": 30, "steps": { "slowAtRatio": 0 } }"#;
        assert!(WeightConfig::from_json(text).is_err());
        let text = r#"{ "baseKg": 30, "steps": { "slowAtRatio": 2.0, "crawlAtRatio": 1.0 } }"#;
        assert!(WeightConfig::from_json(text).is_err());
        let text = r#"{ "baseKg": 0 }"#;
        assert!(WeightConfig::from_json(text).is_err());
    }

    #[test]
    fn missing_keys_take_the_defaults() {
        let cfg = WeightConfig::from_json(r#"{ "baseKg": 25 }"#).expect("valid config");
        assert_eq!(cfg.base_kg, 25.0);
        assert_eq!(cfg.steps, WeightSteps::default());
        assert_eq!(cfg.max_quick_slots, 4);
    }

    #[test]
    fn category_default_is_zero_when_unlisted() {
        let cfg = WeightConfig::from_json(r#"{ "categoryKg": { "food": 0.4 } }"#).expect("valid");
        assert_eq!(cfg.category_default("food"), 0.4);
        assert_eq!(cfg.category_default("ammo"), 0.0);
    }
}
