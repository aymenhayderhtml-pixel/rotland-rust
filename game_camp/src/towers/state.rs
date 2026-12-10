//! Tower state and the `towers` save: which towers were climbed, and the map fog reveal.

use glam::Vec2;
use serde_json::json;

use crate::map::MapExplore;

use super::place::TowerSpot;

/// Save key in `systems.extra` for the climbed towers.
pub const TOWERS_SAVE_ID: &str = "towers";

/// One radio tower in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct Tower {
    pub id: String,
    pub position: Vec2,
    /// The player reached the top at least once.
    pub climbed: bool,
}

/// Every radio tower plus the climbs not yet shown on the map this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Towers {
    pub list: Vec<Tower>,
    /// Indices of towers climbed since the last map update (not saved).
    pending: Vec<usize>,
}

impl Towers {
    /// Fresh towers at the placed spots.
    pub fn new(spots: &[TowerSpot]) -> Self {
        Self {
            list: spots
                .iter()
                .map(|s| Tower {
                    id: s.id.clone(),
                    position: s.position,
                    climbed: false,
                })
                .collect(),
            pending: Vec::new(),
        }
    }

    /// Climbs tower `index`. False when the index is wrong or it was already climbed.
    pub fn climb(&mut self, index: usize) -> bool {
        let Some(tower) = self.list.get_mut(index) else {
            return false;
        };
        if tower.climbed {
            return false;
        }
        tower.climbed = true;
        self.pending.push(index);
        true
    }

    /// True when tower `index` was climbed.
    pub fn is_climbed(&self, index: usize) -> bool {
        self.list.get(index).is_some_and(|t| t.climbed)
    }

    /// How many towers were climbed.
    pub fn climbed_count(&self) -> usize {
        self.list.iter().filter(|t| t.climbed).count()
    }

    /// Positions of the towers climbed since the last call (the map reveals them once).
    pub fn take_pending(&mut self) -> Vec<Vec2> {
        let pending = std::mem::take(&mut self.pending);
        pending
            .into_iter()
            .filter_map(|i| self.list.get(i).map(|t| t.position))
            .collect()
    }

    /// The save value stored under [`TOWERS_SAVE_ID`].
    pub fn to_save(&self) -> serde_json::Value {
        let towers: Vec<serde_json::Value> = self
            .list
            .iter()
            .map(|t| json!({ "id": t.id, "climbed": t.climbed }))
            .collect();
        json!({ "towers": towers })
    }

    /// Restores the climbed flags by tower id. Unknown ids and bad entries are skipped.
    pub fn load_save(&mut self, value: &serde_json::Value) {
        let Some(arr) = value.get("towers").and_then(|v| v.as_array()) else {
            return;
        };
        for entry in arr {
            let Some(id) = entry.get("id").and_then(|v| v.as_str()) else {
                continue;
            };
            let climbed = entry
                .get("climbed")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            if let Some(tower) = self.list.iter_mut().find(|t| t.id == id) {
                tower.climbed = climbed;
            }
        }
    }
}

/// Reveals the map fog around a climbed tower. Returns how many cells were new.
pub fn reveal_tower_fog(map: &mut MapExplore, centre: Vec2, radius: f32) -> usize {
    map.reveal(centre, radius)
}
