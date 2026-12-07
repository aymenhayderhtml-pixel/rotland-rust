//! The `data/metro.json` shape: district, tower, highway, jam and skyline settings.

use std::collections::HashMap;
use std::path::Path;

use glam::Vec2;
use serde::Deserialize;

use crate::metro::herds::HerdsConfig;
use crate::metro::layout::Reserved;

use super::rooftops::{FireEscapesConfig, RooftopsConfig};

fn default_reference_dir() -> Vec2 {
    Vec2::X
}

/// Ring sizes of the city, counted in blocks from the outer edge inward.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DistrictsConfig {
    pub edge_rings: i32,
    pub midtown_rings: i32,
    pub core_blocks: i32,
}

/// A rectangle of blocks (from block `ix`, `iz`, `w` wide, `h` high) held for one reserved kind.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ReservedArea {
    pub kind: Reserved,
    pub ix: i32,
    pub iz: i32,
    pub w: i32,
    pub h: i32,
}

/// Tower floors (min, max) and footprint (min, max metres) for one district.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct DistrictTowers {
    pub floors: [u32; 2],
    pub footprint: [f32; 2],
}

fn default_lod0_distance() -> f32 {
    90.0 // new: DECISIONS 2026-11-26 (fallback for metro.json towers.lod0Distance)
}

fn default_damaged_share() -> f32 {
    0.25 // data: metro.json towers.damagedShare
}

/// One setback step on a landmark tower (`towers.setbacks`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetbackSpec {
    pub at_floor: f32,
    pub footprint_share: f32,
}

/// One prop inside a tower's ground-floor lobby (`towers.lobbyProps`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LobbyProp {
    pub model: String,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}

/// Tower heights, footprints and landmark counts (`towers` in `data/metro.json`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TowersConfig {
    pub edge: DistrictTowers,
    pub midtown: DistrictTowers,
    pub core: DistrictTowers,
    pub floor_height: f32,
    pub landmark_count: [usize; 2],
    pub landmark_floors: [u32; 2],
    pub lot_gap: f32,
    pub max_lots_per_block: usize,
    /// Distance in metres out to which LOD0 tower parts are drawn (`towers.lod0Distance`).
    #[serde(default = "default_lod0_distance")]
    pub lod0_distance: f32,
    /// Setback steps for landmark towers (`towers.setbacks`).
    #[serde(default)]
    pub setbacks: Vec<SetbackSpec>,
    /// Ground-floor lobby interior props (`towers.lobbyProps`).
    #[serde(default)]
    pub lobby_props: Vec<LobbyProp>,
    /// Share of floors rendered as damaged `_floor_c` (`towers.damagedShare`).
    #[serde(default = "default_damaged_share")]
    pub damaged_share: f32,
}

/// The wide highway from the nearest town into the city (`highway` in `data/metro.json`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HighwayConfig {
    pub highway_width: f32,
    pub median_width: f32,
    pub lanes: u32,
    pub shoulder_width: f32,
    pub height_smooth_m: f32,
    pub flatten_edge_m: f32,
    pub town_setback_m: f32,
    /// Length of the highway's last stretch that blends into the flat city ground.
    pub city_blend_m: f32,
}

/// A model id with its relative pick weight.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WeightedModel {
    pub id: String,
    pub weight: u32,
}

/// The evacuation traffic jam on the highway (`jam` in `data/metro.json`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JamConfig {
    pub jam_length: f32,
    pub car_spacing_m: [f32; 2],
    pub car_models: Vec<WeightedModel>,
    pub bus_count: [usize; 2],
    pub army_truck_count: [usize; 2],
    pub body_chance: f32,
    pub luggage_chance: f32,
    pub burnt_chance: f32,
    pub inbound_chance: f32,
    pub avenue_jam_chance: f32,
    pub shoulder_body_chance: f32,
    /// Width of one traffic lane in metres (`laneWidthM`).
    pub lane_width_m: f32,
    /// Maximum random yaw turn of a jammed car, in degrees (`yawJitterDeg`).
    pub yaw_jitter_deg: f32,
    /// How far luggage sits outward from a car's centre line, metres (`luggageOffsetM`).
    pub luggage_offset_m: [f32; 2],
    /// Chance that a luggage spot also has clothes on the asphalt (`clothesSpillChance`).
    pub clothes_spill_chance: f32,
    /// Seat points per car model id, in model-local metres (R38-05).
    #[serde(default)]
    pub seat_offsets: HashMap<String, Vec<[f32; 3]>>,
}

/// Far skyline settings (`skyline` in `data/metro.json`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SkylineConfig {
    pub skyline_distance: f32,
    pub tris_per_tower: usize,
}

/// Everything about New Halden, read from `data/metro.json`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MetroConfig {
    pub key: String,
    pub name: String,
    pub center_distance: f32,
    pub angle_jitter_deg: f32,
    pub size_blocks: i32,
    pub block_size: f32,
    pub street_width: f32,
    pub avenue_width: f32,
    pub avenue_every: i32,
    pub corner_drop_chance: f32,
    pub skirt_width: f32,
    pub districts: DistrictsConfig,
    pub reserved: Vec<ReservedArea>,
    pub towers: TowersConfig,
    pub highway: HighwayConfig,
    pub jam: JamConfig,
    pub skyline: SkylineConfig,
    #[serde(default)]
    pub herds: HerdsConfig,
    #[serde(default)]
    pub life: crate::metro::life::LifeConfig,
    #[serde(default)]
    pub loot: crate::metro::loot::MetroLootConfig,
    #[serde(default)]
    pub climb: crate::metro::climb::ClimbConfig,
    // R43-02: rooftops & fireEscapes
    #[serde(default)]
    pub rooftops: RooftopsConfig,
    #[serde(default)]
    pub fire_escapes: FireEscapesConfig,
    /// Camp-to-Ashford direction the sector angles turn from. Set by the lead after
    /// `WorldLayout::reference_dir()` is known; not stored in the JSON.
    #[serde(skip, default = "default_reference_dir")]
    pub reference_dir: Vec2,
}

impl MetroConfig {
    /// Parses and validates a `metro.json` string.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(json).map_err(|e| format!("metro.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Reads and validates a `metro.json` file.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let json = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&json)
    }
}
