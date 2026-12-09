//! The 3 meal buff slots (V10 S3), saved under the `nutrition` key.

use serde::{Deserialize, Serialize};

use crate::nutrition::config::{MealBuff, NutritionConfig};

/// Save id of the nutrition state in the save file's extra systems.
pub const NUTRITION_SAVE_ID: &str = "nutrition";

/// One active meal buff. The oldest slot is the first of `NutritionState::meals`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MealSlot {
    pub item_id: String,
    pub buff: MealBuff,
    pub amount: f32,
    pub seconds_left: f32,
    pub total_seconds: f32,
}

/// The active meal buffs, oldest first. A 4th meal drops the oldest.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NutritionState {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub meals: Vec<MealSlot>,
}

impl NutritionState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn meals(&self) -> &[MealSlot] {
        &self.meals
    }

    /// Eats one item: if it is a meal, refreshes its slot (or adds one, dropping the oldest
    /// when full). Returns the buff it gave, or None for ordinary food.
    pub fn eat(&mut self, item_id: &str, cfg: &NutritionConfig) -> Option<MealBuff> {
        let def = cfg.meal(item_id)?;
        let total = def.minutes * 60.0;
        if total <= 0.0 {
            return None;
        }
        self.meals.retain(|m| m.item_id != item_id);
        self.meals.push(MealSlot {
            item_id: item_id.to_string(),
            buff: def.buff,
            amount: def.amount,
            seconds_left: total,
            total_seconds: total,
        });
        let slots = cfg.slot_count.max(1);
        while self.meals.len() > slots {
            self.meals.remove(0);
        }
        Some(def.buff)
    }

    /// Counts the buffs down; expired slots are dropped.
    pub fn tick(&mut self, dt: f32) {
        if dt <= 0.0 || !dt.is_finite() {
            return;
        }
        for meal in &mut self.meals {
            meal.seconds_left -= dt;
        }
        self.meals.retain(|m| m.seconds_left > 0.0);
    }

    /// Drops every buff (respawn).
    pub fn clear(&mut self) {
        self.meals.clear();
    }

    /// Total amount of one buff kind from all active slots.
    pub fn bonus(&self, buff: MealBuff) -> f32 {
        self.meals
            .iter()
            .filter(|m| m.buff == buff)
            .map(|m| m.amount)
            .sum()
    }

    /// Multiplier for the player's maximum health.
    pub fn max_health_multiplier(&self) -> f32 {
        1.0 + self.bonus(MealBuff::MaxHp)
    }

    /// Multiplier for stamina regeneration.
    pub fn stamina_multiplier(&self) -> f32 {
        1.0 + self.bonus(MealBuff::StaminaRegen)
    }

    /// Extra warmth insulation.
    pub fn warmth_bonus(&self) -> f32 {
        self.bonus(MealBuff::Warmth)
    }

    /// Extra carry capacity in kg.
    pub fn carry_bonus_kg(&self) -> f32 {
        self.bonus(MealBuff::Carry)
    }

    /// Multiplier for skill XP gain.
    pub fn xp_multiplier(&self) -> f32 {
        1.0 + self.bonus(MealBuff::Xp)
    }

    /// Save value for the `nutrition` key.
    pub fn to_save(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }

    /// Restores from a save value; broken data keeps the current state.
    pub fn from_save(&mut self, data: &serde_json::Value) {
        if let Ok(state) = serde_json::from_value::<NutritionState>(data.clone()) {
            *self = state;
        }
    }
}
