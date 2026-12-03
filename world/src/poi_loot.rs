//! R54-03: about half of the normal POI cabins hold the island cabin's three searchable crates
//! (same table, model and spots). The choice is a pure function of the world seed and the cabin id.

use std::sync::OnceLock;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::generator::WorldGenerator;
use crate::lake::island_content::island_content;
use crate::lake::island_loot::cabin_crate_spots;
use crate::loot::LootSpot;
use crate::poi::PoiInstance;
use crate::poi_pad::CABIN_ID;
use crate::random::DotnetRandom;

/// Loot table of the cabin's containers (data/poi.json cabin lootTable).
const CABIN_TABLE: &str = "cabin"; // data: poi.json cabin lootTable
/// Keeps the crate choice apart from the cabin placement numbers.
const CRATE_SALT: i32 = 0x2F6B_9D41; // new: DECISIONS 2026-12-03 (salt for the crate choice)
/// FNV-1a offset basis and prime, for hashing the cabin id.
const FNV_OFFSET: u32 = 2166136261; // new: DECISIONS 2026-12-03 (FNV-1a offset basis)
const FNV_PRIME: u32 = 16777619; // new: DECISIONS 2026-12-03 (FNV-1a prime)

/// Shape of data/poi_loot.json.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PoiLootConfig {
    /// Share of normal cabins that get the crates (0 = none, 1 = all).
    pub cabin_crate_share: f32,
}

impl Default for PoiLootConfig {
    fn default() -> Self {
        Self {
            cabin_crate_share: 0.5, // data: poi_loot.json cabinCrateShare
        }
    }
}

/// The POI loot config, loaded once. A broken file falls back to the defaults and prints a warning.
pub fn poi_loot_config() -> &'static PoiLootConfig {
    static CONFIG: OnceLock<PoiLootConfig> = OnceLock::new();
    CONFIG.get_or_init(|| {
        let loaded = paths::try_repo_path("data/poi_loot.json")
            .map_err(|e| format!("data/poi_loot.json: {e}"))
            .and_then(|path| std::fs::read_to_string(&path).map_err(|e| format!("poi_loot.json: {e}")))
            .and_then(|text| serde_json::from_str(&text).map_err(|e| format!("poi_loot.json: {e}")));
        loaded.unwrap_or_else(|e| {
            eprintln!("warning: {e}; using built-in poi loot config");
            PoiLootConfig::default()
        })
    })
}

/// Stable hash of the world seed and the cabin id (FNV-1a over the id bytes).
fn id_hash(seed: i32, poi_id: &str) -> i32 {
    let mut h = FNV_OFFSET ^ (seed as u32);
    for b in poi_id.bytes() {
        h = (h ^ b as u32).wrapping_mul(FNV_PRIME);
    }
    h as i32
}

/// True when the cabin `poi_id` in world `seed` gets crates. Each id draws once: below `share`
/// means crates.
pub fn cabin_has_crates(seed: i32, poi_id: &str, share: f32) -> bool {
    let mut rng = DotnetRandom::new(id_hash(seed, poi_id) ^ CRATE_SALT);
    rng.next_double() < share as f64
}

/// Only the normal cabins (placed by the POI placer). The island cabin and town or city buildings
/// have their own rules.
fn is_normal_cabin(poi: &PoiInstance) -> bool {
    poi.building_id == CABIN_ID && poi.id.starts_with("poi_")
}

/// The crates of every normal cabin among `pois` that is picked for crates. Each crate stands on
/// the cabin floor top (`position.y` + `cabinFloorM`) inside the walls, like the island cabin.
pub fn cabin_crates(generator: &WorldGenerator, pois: &[PoiInstance]) -> Vec<LootSpot> {
    let share = poi_loot_config().cabin_crate_share;
    let seed = generator.seed();
    let content = island_content();
    pois.iter()
        .filter(|poi| is_normal_cabin(poi) && cabin_has_crates(seed, &poi.id, share))
        .flat_map(|poi| {
            let origin = Vec2::new(poi.position.x, poi.position.z);
            let floor_y = poi.position.y + content.cabin_floor_m;
            let prefix = format!("{}_crate", poi.id);
            cabin_crate_spots(generator, origin, poi.yaw, floor_y, &content.cabin_crates, CABIN_TABLE, &prefix)
        })
        .collect()
}
