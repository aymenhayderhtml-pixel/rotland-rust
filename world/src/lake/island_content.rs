//! Island content config (data/island_content.json): cabin, yard, scattered props, wrecks, loot.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

/// A fixed prop around the cabin, in the cabin's own frame (x across, z forward).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct YardProp {
    pub model: String,
    pub local_m: [f32; 2],
    pub yaw_deg: f32,
}

/// One wreck on the island or the lake shore.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WreckEntry {
    pub model: String,
    /// `island`, `islandBeach` or `lakeFarShore`.
    pub site: String,
    pub angle_deg: f32,
    /// Loot table of the one crate on dry ground.
    pub loot: String,
}

/// Island content numbers. `Default` is the values of data/island_content.json.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct IslandContent {
    pub cabin_poi: String,
    pub cabin_crates: Vec<[f32; 2]>,
    /// Height of the cabin floor top above the ground under the cabin centre.
    pub cabin_floor_m: f32,
    pub cabin_yard: Vec<YardProp>,
    pub tree_count: usize,
    pub bush_count: usize,
    pub rock_count: usize,
    pub reed_count: usize,
    pub land_margin_m: f32,
    pub min_spacing_m: f32,
    pub clear_radius_m: f32,
    pub path_half_width_m: f32,
    pub reed_shore_min_m: f32,
    pub reed_shore_max_m: f32,
    pub tree_models: Vec<String>,
    pub bush_models: Vec<String>,
    pub rock_models: Vec<String>,
    pub reed_models: Vec<String>,
    pub motor_wreck_spot_m: f32,
    pub motor_float_spot_m: f32,
    pub wreck_depth_m: f32,
    pub crate_land_margin_m: f32,
    pub beach_boat_m: f32,
    pub beach_crate_m: f32,
    pub wrecks: Vec<WreckEntry>,
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

impl Default for IslandContent {
    fn default() -> Self {
        Self {
            cabin_poi: "cabin".into(), // data: island_content.json cabinPoi
            cabin_crates: vec![[1.5, -1.0], [-1.9, -0.9], [-0.3, 1.2]], // data: island_content.json cabinCrates
            cabin_floor_m: 0.1, // data: island_content.json cabinFloorM (tools/blender/buildings/kit.py FLOOR_TOP)
            cabin_yard: vec![
                // data: island_content.json cabinYard
                yard("fishing_rack", [-4.6, 0.6], 0.0), // data: island_content.json cabinYard
                yard("barrel_rusty", [4.4, 1.4], 0.0), // data: island_content.json cabinYard
                yard("stump", [-4.0, -3.6], 30.0), // data: island_content.json cabinYard
                yard("log_fallen", [4.2, -3.8], -20.0), // data: island_content.json cabinYard
                yard("barrel_rusty", [4.6, -0.9], 60.0), // data: island_content.json cabinYard
            ],
            tree_count: 14,  // data: island_content.json treeCount
            bush_count: 18,  // data: island_content.json bushCount
            rock_count: 8,   // data: island_content.json rockCount
            reed_count: 12,  // data: island_content.json reedCount
            land_margin_m: 4.0,  // data: island_content.json landMarginM
            min_spacing_m: 2.5,  // data: island_content.json minSpacingM
            clear_radius_m: 6.0, // data: island_content.json clearRadiusM
            path_half_width_m: 2.5, // data: island_content.json pathHalfWidthM
            reed_shore_min_m: 0.8, // data: island_content.json reedShoreMinM
            reed_shore_max_m: 4.0, // data: island_content.json reedShoreMaxM
            tree_models: strings(&["tree_pine_01", "tree_pine_02", "tree_broadleaf_01", "tree_birch"]),
            bush_models: strings(&["bush_01"]),
            rock_models: strings(&["rock_01", "rock_02", "boulder_big"]),
            reed_models: strings(&["reeds", "cattails"]),
            motor_wreck_spot_m: -1.5, // data: island_content.json motorWreckSpotM
            motor_float_spot_m: 6.0,  // data: island_content.json motorFloatSpotM
            wreck_depth_m: 0.8,       // data: island_content.json wreckDepthM
            crate_land_margin_m: 1.0, // data: island_content.json crateLandMarginM
            beach_boat_m: 3.0,        // data: island_content.json beachBoatM
            beach_crate_m: 6.0,       // data: island_content.json beachCrateM
            wrecks: vec![
                // data: island_content.json wrecks
                wreck("fishing_boat_wreck", "island", 0.0), // data: island_content.json wrecks
                wreck("fishing_boat_wreck", "lakeFarShore", 0.0), // data: island_content.json wrecks
                wreck("rowboat_flipped", "islandBeach", -40.0), // data: island_content.json wrecks
            ],
        }
    }
}

fn yard(model: &str, local_m: [f32; 2], yaw_deg: f32) -> YardProp {
    YardProp { model: model.into(), local_m, yaw_deg }
}

fn wreck(model: &str, site: &str, angle_deg: f32) -> WreckEntry {
    WreckEntry { model: model.into(), site: site.into(), angle_deg, loot: "cabin".into() }
}

/// Loads `data/island_content.json` via `paths::try_repo_path`.
pub fn load_island_content() -> Result<IslandContent, String> {
    let path = paths::try_repo_path("data/island_content.json")
        .map_err(|e| format!("data/island_content.json: {e}"))?;
    let json = std::fs::read_to_string(&path)
        .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
    serde_json::from_str(&json).map_err(|e| format!("failed to parse island_content.json: {e}"))
}

/// The island content, loaded once. A broken file falls back to the defaults and prints a warning.
pub fn island_content() -> &'static IslandContent {
    static CONTENT: OnceLock<IslandContent> = OnceLock::new();
    CONTENT.get_or_init(|| {
        load_island_content().unwrap_or_else(|e| {
            eprintln!("warning: {e}; using built-in island content");
            IslandContent::default()
        })
    })
}
