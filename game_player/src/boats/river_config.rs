//! The river boat's stretch, from `data/river_boat.json` (R50-08). Its speeds and hull come from `BoatConfig`.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// The one free rowing boat on a river stretch.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RiverBoatConfig {
    /// Name of the river in `data/rivers.json`.
    pub river_name: String,
    /// Arc length (m) along the river where the stretch starts.
    pub start_m: f32,
    /// Length (m) of the stretch.
    pub length_m: f32,
    /// How far (m) into the stretch the boat is moored.
    pub spawn_near_start_m: f32,
    /// Water under the hull must be at least this deep (m).
    pub min_depth_m: f32,
    /// The river must be at least this wide (m) on the stretch.
    pub min_width_m: f32,
    /// Mooring: the hull stands this far (m) in from the edge of the usable water, to row away from.
    pub moor_gap_m: f32,
    /// Mooring: this much clear water (m) ahead and astern of the moored hull.
    pub moor_room_m: f32,
    /// Mooring: how far along the stretch (m) the search for such a spot goes.
    pub moor_search_m: f32,
    /// Getting out: the dry bank must be within this distance (m) of the boat.
    pub exit_dry_within_m: f32,
    /// Getting out: steps (m) from the hull side when looking for the dry bank.
    pub exit_side_step_m: f32,
}

impl Default for RiverBoatConfig {
    fn default() -> Self {
        Self {
            // data: river_boat.json riverName
            river_name: "mire_creek".to_string(),
            // data: river_boat.json startM
            start_m: 1600.0,
            // data: river_boat.json lengthM
            length_m: 2840.0,
            // data: river_boat.json spawnNearStartM
            spawn_near_start_m: 20.0,
            // data: river_boat.json minDepthM
            min_depth_m: 0.3,
            // data: river_boat.json minWidthM
            min_width_m: 4.0,
            // data: river_boat.json mooringGapM
            moor_gap_m: 0.5,
            // data: river_boat.json mooringRoomM
            moor_room_m: 6.0,
            // data: river_boat.json mooringSearchM
            moor_search_m: 200.0,
            // data: river_boat.json exitDryWithinM
            exit_dry_within_m: 3.0,
            // data: river_boat.json exitSideStepM
            exit_side_step_m: 0.1,
        }
    }
}

impl RiverBoatConfig {
    pub fn from_repo() -> Result<Self, Box<dyn std::error::Error>> {
        Self::load(&paths::repo_path("data/river_boat.json"))
    }

    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let text = std::fs::read_to_string(path)?;
        Ok(serde_json::from_str(&text)?)
    }

    /// End of the stretch (arc length, m).
    pub fn end_m(&self) -> f32 {
        self.start_m + self.length_m
    }
}
