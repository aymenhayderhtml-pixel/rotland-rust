//! Placement tuning for wild horse herds, loaded from `data/horse_herds.json`.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Placement tuning loaded from `data/horse_herds.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HerdPlaceConfig {
    pub cell_size_m: f32,
    pub spawn_chance: f32,
    pub herd_min: usize,
    pub herd_max: usize,
    pub core_margin_m: f32,
    pub sight_range_m: f32,
    pub road_pad_m: f32,
    pub member_min_dist_m: f32,
    pub member_max_dist_m: f32,
    pub max_slope_deg: f32,
    pub lake_shore_pad_m: f32,
    pub indoors_pad_m: f32,
    pub settlement_clear_pad_m: f32,
    pub trail_half_width_m: f32,
    pub highway_half_width_m: f32,
    pub city_road_half_width_m: f32,
    pub cell_edge_pad_m: f32,
    pub coat_count: u8,
    pub min_spacing_m: f32,
}

impl Default for HerdPlaceConfig {
    fn default() -> Self {
        Self {
            // data: horse_herds.json cellSizeM
            cell_size_m: 260.0,
            // data: horse_herds.json spawnChance
            spawn_chance: 0.85,
            // data: horse_herds.json herdMin
            herd_min: 3,
            // data: horse_herds.json herdMax
            herd_max: 5,
            // data: horse_herds.json coreMarginM
            core_margin_m: 2400.0,
            // data: horse_herds.json sightRangeM
            sight_range_m: 110.0,
            // data: horse_herds.json roadPadM
            road_pad_m: 10.0,
            // data: horse_herds.json memberMinDistM
            member_min_dist_m: 3.0,
            // data: horse_herds.json memberMaxDistM
            member_max_dist_m: 6.0,
            // data: horse_herds.json maxSlopeDeg
            max_slope_deg: 25.0,
            // data: horse_herds.json lakeShorePadM
            lake_shore_pad_m: 2.0,
            // data: horse_herds.json indoorsPadM
            indoors_pad_m: 4.0,
            // data: horse_herds.json settlementClearPadM
            settlement_clear_pad_m: 15.0,
            // data: horse_herds.json trailHalfWidthM
            trail_half_width_m: 2.0,
            // data: horse_herds.json highwayHalfWidthM
            highway_half_width_m: 4.0,
            // data: horse_herds.json cityRoadHalfWidthM
            city_road_half_width_m: 4.0,
            // data: horse_herds.json cellEdgePadM
            cell_edge_pad_m: 12.0,
            // data: horse_herds.json coatCount
            coat_count: 4,
            // data: horse_herds.json minSpacingM
            min_spacing_m: 2.5,
        }
    }
}

impl HerdPlaceConfig {
    /// Loads `data/horse_herds.json` via `paths::try_repo_path`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::try_repo_path("data/horse_herds.json")
            .map_err(|e| format!("data/horse_herds.json: {e}"))?;
        Self::load_from_file(path)
    }

    /// Loads herd placement config from an explicit file path.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let json = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let cfg: Self = serde_json::from_str(&json)
            .map_err(|e| format!("failed to parse {}: {e}", path.display()))?;
        if cfg.cell_size_m <= 0.0 || cfg.herd_min == 0 || cfg.herd_max < cfg.herd_min || cfg.coat_count == 0 {
            return Err("horse_herds.json has invalid values".to_string());
        }
        Ok(cfg)
    }
}
