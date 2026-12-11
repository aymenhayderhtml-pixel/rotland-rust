//! World aging config (V10 W7): the numbers in `data/world_aging.json`.

use serde::{Deserialize, Serialize};

/// The whole of `data/world_aging.json`. Shares are fractions in `0..=1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WorldAgingConfig {
    /// The game day on which nothing has aged yet.
    pub first_day: i32,
    /// Share of street and house lamps lost per day past `first_day`.
    pub lamp_dead_per_day: f32,
    /// Most lamps that can ever die (keeps some lit).
    pub lamp_dead_max_share: f32,
    /// Fresh-food chance lost per day past `first_day`, as a share of the base chance.
    pub loot_fresh_per_day: f32,
    /// Fresh-food chance never falls below this share of the base chance.
    pub loot_fresh_floor: f32,
    /// Share of ruin and house walls that gain vines per day past `first_day`.
    pub vine_per_day: f32,
    /// Most walls that can ever get vines.
    pub vine_max_share: f32,
    /// Most vine strips on one wall.
    pub vine_max_strips: u32,
    /// Height of one vine strip, metres.
    pub vine_height_m: f32,
    /// Width of one vine strip, metres.
    pub vine_width_m: f32,
    /// Side-to-side spread of the strips on one wall, metres.
    pub vine_spread_m: f32,
    /// Salt for every seeded pick, so the same world ages the same way.
    pub seed: u32,
}

impl WorldAgingConfig {
    /// Parses the JSON text of `data/world_aging.json`.
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("could not parse world_aging.json: {e}"))
    }

    /// Reads `data/world_aging.json` from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/world_aging.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("could not read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }
}
