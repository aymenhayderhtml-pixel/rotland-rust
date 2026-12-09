//! Meal buff vocabulary and `data/nutrition.json` (V10 S3).

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// One kind of meal buff. The meaning of a meal's `amount` depends on it:
/// a fraction for `MaxHp`, `StaminaRegen`, `Warmth` and `Xp`, kilograms for `Carry`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MealBuff {
    #[default]
    MaxHp,
    StaminaRegen,
    Warmth,
    Carry,
    Xp,
}

impl MealBuff {
    /// Short label for the HUD pill.
    pub fn short(self) -> &'static str {
        match self {
            Self::MaxHp => "HP",
            Self::StaminaRegen => "STA",
            Self::Warmth => "WARM",
            Self::Carry => "CARRY",
            Self::Xp => "XP",
        }
    }

    /// Full name for toasts and tooltips.
    pub fn label(self) -> &'static str {
        match self {
            Self::MaxHp => "Max HP",
            Self::StaminaRegen => "Stamina regen",
            Self::Warmth => "Warmth",
            Self::Carry => "Carry",
            Self::Xp => "XP gain",
        }
    }
}

/// What one food item gives when eaten as a cooked meal.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MealBuffDef {
    pub buff: MealBuff,
    pub amount: f32,
    /// How long the buff stays in its slot.
    pub minutes: f32,
}

impl Default for MealBuffDef {
    fn default() -> Self {
        Self {
            buff: MealBuff::MaxHp,
            amount: 0.0,
            // new: DECISIONS 2026-12-10 (lead default; owner to tune)
            minutes: 10.0,
        }
    }
}

/// `data/nutrition.json`: how many meal slots and which food gives which buff.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NutritionConfig {
    /// How many meal buffs can be active at once; a new one past this replaces the oldest.
    pub slot_count: usize,
    /// Buffs by item id in `data/items.json`.
    pub meals: BTreeMap<String, MealBuffDef>,
}

impl Default for NutritionConfig {
    fn default() -> Self {
        Self {
            // data: nutrition.json slotCount
            slot_count: 3,
            meals: BTreeMap::new(),
        }
    }
}

impl NutritionConfig {
    /// Loads `data/nutrition.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/nutrition.json");
        Self::load(&path)
    }

    /// Reads a nutrition JSON file at `path`.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses `data/nutrition.json` text and checks the numbers.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| format!("nutrition.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Rejects a zero slot count and bad meal numbers.
    pub fn validate(&self) -> Result<(), String> {
        if self.slot_count == 0 {
            return Err("nutrition.json: slotCount must be at least 1".into());
        }
        for (id, meal) in &self.meals {
            if !meal.minutes.is_finite() || meal.minutes <= 0.0 {
                return Err(format!("nutrition.json: meal '{id}' has minutes <= 0"));
            }
            if !meal.amount.is_finite() || meal.amount < 0.0 {
                return Err(format!("nutrition.json: meal '{id}' has a bad amount"));
            }
        }
        Ok(())
    }

    /// The buff one item gives as a meal, if it is one.
    pub fn meal(&self, item_id: &str) -> Option<&MealBuffDef> {
        self.meals.get(item_id)
    }
}
