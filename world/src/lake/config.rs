use std::path::Path;
use serde::{Deserialize, Serialize};

/// Shore noise configuration for wobbly coastline.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShoreNoiseConfig {
    pub amplitude: f32,
    pub frequency: f32,
}

/// Fishing village configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VillageConfig {
    pub count: usize,
    pub sizes: Vec<[f32; 2]>,
}

/// Docks and piers configuration.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DocksConfig {
    pub count: usize,
    pub width: f32,
    pub length: f32,
    #[serde(default = "default_deck_height")]
    pub deck_height: f32,
}

/// Lake island configuration (data/lake.json `island`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IslandConfig {
    /// Distance of the island centre to the right of the dock-0 line, metres.
    pub island_side_m: f32,
    /// Distance of the island centre back towards the lake centre from the dock-0 line, metres.
    pub island_away_m: f32,
    /// Radius of the island at the waterline, metres.
    pub ground_radius_m: f32,
    /// Beach width, inland from the waterline, metres.
    pub beach_width_m: f32,
    /// Shallow shelf width around the island, metres.
    pub shelf_width_m: f32,
    /// Height of the flat top above the water level, metres.
    pub rise_m: f32,
    /// Amplitude of the irregular outline, metres.
    pub edge_noise_m: f32,
    /// Number of waves in the irregular outline.
    pub edge_noise_waves: f32,
    /// Width over which sand fades to grass past the beach, metres.
    pub paint_blend_m: f32,
}

/// Configuration data loaded from data/lake.json.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LakeConfigData {
    pub distance_from_camp: f32,
    pub radius: [f32; 2],
    pub shore_noise: ShoreNoiseConfig,
    pub beach_width: f32,
    pub shallow_width: f32,
    pub max_depth: f32,
    pub water_level_above_shore: f32,
    #[serde(default = "default_deck_height")]
    pub deck_height: f32,
    #[serde(default = "default_water_grid_cell")]
    pub water_grid_cell: f32,
    #[serde(default = "default_boat_draft")]
    pub boat_draft: f32,
    #[serde(default = "default_buoy_draft")]
    pub buoy_draft: f32,
    pub village: VillageConfig,
    pub docks: DocksConfig,
    pub angle_from_city: f32,
    pub beach_blend: f32,
    pub shore_samples: usize,
    pub region_margin: f32,
    #[serde(default = "default_sand")]
    pub sand: [u8; 3],
    #[serde(default = "default_wet_sand")]
    pub wet_sand: [u8; 3],
    #[serde(default = "default_lake_bed")]
    pub lake_bed: [u8; 3],
    /// Optional island in the lake; a missing block means no island.
    #[serde(default)]
    pub island: Option<IslandConfig>,
}

fn default_deck_height() -> f32 {
    // data: lake.json deckHeight
    0.4
}

fn default_water_grid_cell() -> f32 {
    // data: lake.json waterGridCell
    5.0
}

fn default_boat_draft() -> f32 {
    // data: lake.json boatDraft
    0.18
}

fn default_buoy_draft() -> f32 {
    // data: lake.json buoyDraft
    0.2
}

fn default_sand() -> [u8; 3] {
    // data: lake.json sand
    [214, 196, 156]
}

fn default_wet_sand() -> [u8; 3] {
    // data: lake.json wetSand
    [148, 128, 94]
}

fn default_lake_bed() -> [u8; 3] {
    // data: lake.json lakeBed
    [58, 56, 38]
}

pub type LakeConfig = LakeConfigData;

impl Default for LakeConfigData {
    fn default() -> Self {
        Self {
            // data: lake.json distanceFromCamp
            distance_from_camp: 1500.0,
            // data: lake.json radius
            radius: [260.0, 200.0],
            shore_noise: ShoreNoiseConfig {
                // data: lake.json shoreNoise
                amplitude: 12.0,
                // data: lake.json shoreNoise
                frequency: 0.02,
            },
            // data: lake.json beachWidth
            beach_width: 14.0,
            // data: lake.json shallowWidth
            shallow_width: 12.0,
            // data: lake.json maxDepth
            max_depth: 8.0,
            // data: lake.json waterLevelAboveShore
            water_level_above_shore: 0.3,
            deck_height: default_deck_height(),
            water_grid_cell: default_water_grid_cell(),
            // data: lake.json boatDraft
            boat_draft: default_boat_draft(),
            // data: lake.json buoyDraft
            buoy_draft: default_buoy_draft(),
            village: VillageConfig {
                // data: lake.json village
                count: 8,
                sizes: vec![
                    // data: lake.json village
                    [14.0, 10.0],
                    // data: lake.json village
                    [12.0, 8.0],
                    // data: lake.json village
                    [16.0, 12.0],
                    // data: lake.json village
                    [10.0, 8.0],
                    // data: lake.json village
                    [12.0, 10.0],
                    // data: lake.json village
                    [14.0, 12.0],
                    // data: lake.json village
                    [10.0, 10.0],
                    // data: lake.json village
                    [12.0, 8.0],
                ],
            },
            docks: DocksConfig {
                // data: lake.json docks
                count: 3,
                width: 4.0,
                // data: lake.json docks
                length: 20.0,
                deck_height: default_deck_height(),
            },
            angle_from_city: 180.0,
            // data: lake.json beachBlend
            beach_blend: 16.0,
            // data: lake.json shoreSamples
            shore_samples: 128,
            // data: lake.json regionMargin
            region_margin: 32.0,
            // data: lake.json sand
            sand: default_sand(),
            // data: lake.json wetSand
            wet_sand: default_wet_sand(),
            // data: lake.json lakeBed
            lake_bed: default_lake_bed(),
            island: Some(IslandConfig {
                // data: lake.json islandSideM
                island_side_m: 90.0,
                // data: lake.json islandAwayM
                island_away_m: 40.0,
                // data: lake.json groundRadiusM
                ground_radius_m: 34.0,
                // data: lake.json beachWidthM
                beach_width_m: 8.0,
                // data: lake.json shelfWidthM
                shelf_width_m: 50.0,
                // data: lake.json riseM
                rise_m: 2.0,
                // data: lake.json edgeNoiseM
                edge_noise_m: 2.5,
                // data: lake.json edgeNoiseWaves
                edge_noise_waves: 3.0,
                // data: lake.json paintBlendM
                paint_blend_m: 4.0,
            }),
        }
    }
}

impl LakeConfigData {
    pub fn validate(&self) -> Result<(), String> {
        let ok = self.distance_from_camp > 0.0
            && self.radius[0] > 0.0
            && self.radius[1] > 0.0
            && self.shore_noise.amplitude >= 0.0
            && self.shore_noise.frequency > 0.0
            && self.beach_width >= 0.0
            && self.shallow_width >= 0.0
            && self.max_depth > 0.0
            && self.water_level_above_shore >= 0.0
            && self.deck_height > 0.0
            && self.water_grid_cell > 0.0
            && self.boat_draft >= 0.0
            && self.buoy_draft >= 0.0
            && self.village.count > 0
            && !self.village.sizes.is_empty()
            && self.docks.count > 0
            && self.docks.width > 0.0
            && self.docks.length > 0.0
            && self.docks.deck_height > 0.0
            && self.beach_blend >= 0.0
            && self.shore_samples >= 4
            && self.region_margin >= 0.0;
        if !ok {
            return Err("LakeConfigData has invalid values".to_string());
        }
        Ok(())
    }

    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, std::io::Error> {
        let content = std::fs::read_to_string(path)?;
        let data: Self = serde_json::from_str(&content)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        data.validate()
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(data)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        let data: Self = serde_json::from_str(json)?;
        Ok(data)
    }
}
