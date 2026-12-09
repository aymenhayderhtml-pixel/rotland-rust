//! Meal buffs and food spoilage (V10 S3): 3 meal slots from `data/nutrition.json`,
//! freshness on food stacks in the bag, saved under the `nutrition` key.

mod config;
mod spoil;
mod state;
#[cfg(test)]
mod tests;

pub use config::{MealBuff, MealBuffDef, NutritionConfig};
pub use spoil::{after_hours, freshness, take_one, tick_inventory, worst_freshness};
pub use state::{MealSlot, NutritionState, NUTRITION_SAVE_ID};
