//! Heavy salvage on foot (R61): the walking multiplier for carrying a heavy item.
//! The rule lives in `game_player::heavy_carry`; this file loads `data/carry.json` once and
//! combines the result with the walking multiplier of the frame.

// new: DECISIONS 2026-12-10 (one slow only: the weight system). Kept for its tests; the game
// no longer calls it from the move frame.
#![allow(dead_code)]

use std::sync::OnceLock;

use game::heavy_carry::{HeavyCarryConfig, carries_heavy, heavy_speed_mul};
use game::{Inventory, ItemRegistry};

/// Lowest walking multiplier after heavy carry is applied: walking never stops.
// new: DECISIONS 2026-12-05 (walking never stops)
const MIN_WALK_MUL: f32 = 0.3;

/// The walking multiplier from the bag: `heavySpeedMul` when a heavy item is carried, else 1.0.
pub fn heavy_mul_for_player(inv: &Inventory, items: &ItemRegistry, cfg: &HeavyCarryConfig) -> f32 {
    heavy_speed_mul(carries_heavy(inv, items), cfg)
}

/// Parses and checks the text of `data/carry.json`. Returns the error text when it is bad.
pub fn load_config_from(text: &str) -> Result<HeavyCarryConfig, String> {
    let cfg = HeavyCarryConfig::from_json(text)?;
    cfg.validate()?;
    Ok(cfg)
}

/// A bad config never hides: it is logged and the walk gets no slowdown (multiplier 1.0).
pub fn config_or_no_slowdown(loaded: Result<HeavyCarryConfig, String>) -> HeavyCarryConfig {
    loaded.unwrap_or_else(|err| {
        log::error!("{err}; heavy carry slowdown is off");
        HeavyCarryConfig { speed_mul: 1.0 }
    })
}

/// The config from `data/carry.json`, read once per run.
pub fn load_config() -> HeavyCarryConfig {
    static CFG: OnceLock<HeavyCarryConfig> = OnceLock::new();
    *CFG.get_or_init(|| {
        let loaded = std::fs::read_to_string(paths::repo_path("data/carry.json"))
            .map_err(|e| format!("carry.json: {e}"))
            .and_then(|text| load_config_from(&text));
        config_or_no_slowdown(loaded)
    })
}

/// Walking multiplier after the water and crawl multipliers, with the heavy multiplier applied.
/// The floor stops walking, but it never speeds up a walk that was already slower than the floor
/// (crawling in water is 0.35 times the water multiplier, which can be below 0.3).
pub fn walk_mul_with_heavy(base_mul: f32, heavy_mul: f32) -> f32 {
    (base_mul * heavy_mul).max(MIN_WALK_MUL).min(base_mul)
}
