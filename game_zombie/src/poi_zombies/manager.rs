//! POI zombie spawner and building clear tracker.
//!
//! Port of `scripts/World/PoiManager.cs`. Keeps loaded buildings and the zombies they wake.
//! A building wakes once when the player comes within the approach distance. Its zombies
//! stand still at spawn markers until they see or hear the player. A visited building never
//! wakes again, so killed zombies stay dead.

use std::collections::{HashMap, HashSet};

use world::{PoiConfig, PoiConfigData};

use crate::spawner_config::{SpawnConfig, SpawnerRng};

mod clear;
mod save;
mod spawn;

/// Default approach distance in metres if config is unavailable (matches data/poi.json).
pub const DEFAULT_APPROACH_DISTANCE: f32 = 35.0;
/// Default cap on active zombies from buildings (matches data/poi.json).
pub const DEFAULT_MAX_ACTIVE_ZOMBIES: usize = 16;
/// Default despawn distance in metres (matches data/spawning.json / PoiManager.cs).
pub const DEFAULT_DESPAWN_DISTANCE: f32 = 120.0;

fn load_default_poi_config() -> PoiConfigData {
    let path = paths::repo_path("data/poi.json");
    PoiConfig::load_from_file(&path).unwrap_or_else(|_| {
        let fallback_json = include_str!("../../../data/poi.json");
        PoiConfig::from_json(fallback_json).unwrap_or_default()
    })
}

/// Pure logic manager for zombies waiting inside and around POI buildings.
// Godot: PoiManager.cs
#[derive(Clone, Debug)]
pub struct PoiZombies {
    pub world_seed: i32,
    pub approach_distance: f32,
    pub max_active_zombies: usize,
    pub despawn_dist: f32,
    pub is_night: bool,
    pub visited: HashSet<String>,
    pub remaining: HashMap<String, usize>,
    pub pending_spawns: HashMap<String, usize>,
    pub zombie_to_poi: HashMap<u64, String>,
    pub awake: HashSet<u64>,
    pub config: PoiConfigData,
    pub spawn_config: Option<SpawnConfig>,
    pub spawner_rng: SpawnerRng,
}

impl PoiZombies {
    /// Creates a manager loading configuration from `data/poi.json` and `data/spawning.json`.
    pub fn new(world_seed: i32) -> Self {
        let config = load_default_poi_config();
        Self::with_config(world_seed, config)
    }

    /// Creates a manager with custom POI configuration.
    pub fn with_config(world_seed: i32, config: PoiConfigData) -> Self {
        let approach_distance = if config.approach_distance > 0.0 {
            config.approach_distance
        } else {
            DEFAULT_APPROACH_DISTANCE
        };
        let max_active_zombies = if config.max_active_zombies > 0 {
            config.max_active_zombies as usize
        } else {
            DEFAULT_MAX_ACTIVE_ZOMBIES
        };
        let spawn_config = SpawnConfig::load_default().ok();
        let despawn_dist = spawn_config
            .as_ref()
            .map_or(DEFAULT_DESPAWN_DISTANCE, |c| c.despawn_dist);

        Self {
            world_seed,
            approach_distance,
            max_active_zombies,
            despawn_dist,
            is_night: false,
            visited: HashSet::new(),
            remaining: HashMap::new(),
            pending_spawns: HashMap::new(),
            zombie_to_poi: HashMap::new(),
            awake: HashSet::new(),
            config,
            spawn_config,
            spawner_rng: SpawnerRng::new(world_seed as u64),
        }
    }

    /// True if the building has woken before or was loaded from a visit save.
    // Godot: PoiManager.cs IsVisited
    pub fn is_visited(&self, poi_id: &str) -> bool {
        self.visited.contains(poi_id)
    }
}

impl Default for PoiZombies {
    fn default() -> Self {
        Self::new(0)
    }
}

#[cfg(test)]
mod tests;
