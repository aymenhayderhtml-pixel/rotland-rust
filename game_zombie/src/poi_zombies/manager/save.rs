//! Saving and loading visited POIs.

use serde_json::Value;

use super::PoiZombies;
use super::super::save::{from_save_visited_pois, to_save_visited_pois};

impl PoiZombies {
    /// Serializes visited POIs matching Godot WorldState save format.
    // Godot: WorldState.cs Save() -> ["visited_pois"]
    pub fn to_save(&self) -> Value {
        to_save_visited_pois(&self.visited)
    }

    /// Loads visited POIs matching Godot WorldState load format.
    // Godot: WorldState.cs Load() -> SaveData.GetList(data, "visited_pois")
    pub fn from_save(&mut self, data: &Value) {
        self.visited = from_save_visited_pois(data);
        self.remaining.clear();
        self.pending_spawns.clear();
        self.zombie_to_poi.clear();
        self.awake.clear();
    }
}
