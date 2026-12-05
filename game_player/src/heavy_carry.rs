//! Heavy salvage (R61): carrying at least one heavy item slows walking. Pure rule; the numbers
//! live in `data/carry.json`. Nothing applies it to the player here (see the frame code).

use game_core::items::{Inventory, ItemRegistry};
use serde::{Deserialize, Serialize};

/// Walking speed while carrying a heavy item (`data/carry.json`, key `heavySpeedMul`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct HeavyCarryConfig {
    #[serde(rename = "heavySpeedMul")]
    pub speed_mul: f32,
}

/// Lowest allowed value: walking never stops.
// new: DECISIONS 2026-12-05 (walking never stops)
const MIN_SPEED_MUL: f32 = 0.3;

impl HeavyCarryConfig {
    /// Parses the text of `data/carry.json`. Other keys (such as `_why`) are ignored.
    pub fn from_json(text: &str) -> Result<HeavyCarryConfig, String> {
        serde_json::from_str(text).map_err(|e| format!("carry.json: {e}"))
    }

    /// Rejects a speed multiplier outside `0.3..=1.0`.
    pub fn validate(&self) -> Result<(), String> {
        if (MIN_SPEED_MUL..=1.0).contains(&self.speed_mul) {
            Ok(())
        } else {
            Err(format!(
                "heavySpeedMul {} is outside {}..=1.0",
                self.speed_mul, MIN_SPEED_MUL
            ))
        }
    }
}

/// True when any slot of the bag holds an item whose definition is `heavy`.
pub fn carries_heavy(inv: &Inventory, items: &ItemRegistry) -> bool {
    inv.slots()
        .iter()
        .flatten()
        .any(|stack| items.get(&stack.item_id).is_some_and(|def| def.heavy))
}

/// The walking speed multiplier: the config value when carrying, otherwise 1.0.
pub fn heavy_speed_mul(carries: bool, cfg: &HeavyCarryConfig) -> f32 {
    if carries { cfg.speed_mul } else { 1.0 }
}
