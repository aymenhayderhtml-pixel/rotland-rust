//! The generator's own state: seed, configs, layouts and the cached cabin placements.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use glam::{IVec2, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::biome::layout::{WorldLayout, WorldLayoutData};
use crate::biome::registry::BiomeRegistry;
use crate::city::{CityGround, CityLayout};
use crate::color::Color;
use crate::generator_world::RoadHeightField;
use crate::lake::LakeLayout;
use crate::metro::MetroWorld;
use crate::noise::GodotNoise;
use crate::poi::{PoiConfigData, PoiInstance};
use crate::poi_pad::PoiPadConfig;
use crate::rivers::RiverNetwork;
use crate::roads::RoadNetwork;
use crate::rail::{RailHeightField, RailLine};
use crate::scatter::ScatterConfigData;
use crate::settlement::{SettlementConfigData, SettlementSite};
use crate::terrain_paint::TerrainPaint;
use crate::terrain_shape::TerrainShape;
use crate::towns::TownSite;

/// A flat-shaded triangle with local vertex positions, surface normal, and RGBA color.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GroundTriangle {
    pub positions: [Vec3; 3],
    pub normal: Vec3,
    pub color: Color,
}

/// The 33x33 height samples and flat-shaded triangle list for one 64m chunk.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChunkGround {
    pub coord: IVec2,
    pub heights: Vec<f32>,
    pub triangles: Vec<GroundTriangle>,
    /// Subway shaft cells (32x32, true = cut, no ground there). None when no shaft touches the chunk.
    pub holes: Option<Vec<bool>>,
}

/// Makes the terrain from a seed, biome registry, world layout, and settlement config.
pub struct WorldGenerator {
    pub(crate) seed: i32,
    pub(crate) config: SettlementConfigData,
    pub(crate) scatter_config: ScatterConfigData,
    pub(crate) poi_config: PoiConfigData,
    pub(crate) biome_registry: BiomeRegistry,
    pub(crate) layout_data: WorldLayoutData,
    pub(crate) layout: WorldLayout,
    pub(crate) origin: Vec2,
    pub(crate) core_radius_sq: f32,
    pub(crate) biome: GodotNoise,
    pub(crate) shape: TerrainShape,
    pub(crate) paint: TerrainPaint,
    pub(crate) settlements: Vec<SettlementSite>,
    pub(crate) city: Option<CityLayout>,
    pub(crate) city_ground: Option<CityGround>,
    pub(crate) lake: Option<LakeLayout>,
    pub(crate) towns: Vec<TownSite>,
    pub(crate) town_avg_heights: Vec<f32>,
    pub(crate) roads: RoadNetwork,
    pub(crate) road_heights: RoadHeightField,
    /// R101: the rail loop through the outer towns and its graded bed.
    pub(crate) rail: RailLine,
    pub(crate) rail_heights: RailHeightField,
    pub(crate) rail_data: crate::rail::RailData,
    pub(crate) rivers: RiverNetwork,
    pub(crate) crossings: Vec<(Vec2, f32, f32)>,
    pub(crate) towns_data: crate::towns::TownsData,
    pub(crate) has_outer: bool,
    pub(crate) metro: Option<MetroWorld>,
    /// R54-02: cabin pad rules (data/poi_pad.json).
    pub(crate) poi_pad: PoiPadConfig,
    /// R54: true only in the Godot comparison test (Godot has no cabin pads).
    pub(crate) cabin_pads_off: bool,
    /// MINE-2A: the mineral mine's site (None when the world has no outer world or no mine data).
    pub(crate) mine: Option<crate::mine::MinePlacement>,
    /// V10 W4B: the Sector 4 Bunker's hatch site (None when the world has no bunker data).
    pub(crate) bunker: Option<crate::bunker::BunkerPlacement>,
    /// V10 W5 W4C: the New Halden Sewers' manhole site (None when the world has no city).
    pub(crate) sewers: Option<crate::sewers::SewerPlacement>,
    /// R54-02: cabins placed in each chunk, filled on first use (pure, so safe to reuse).
    pub(crate) cabin_cache: Mutex<HashMap<IVec2, Arc<Vec<PoiInstance>>>>,
}
