//! Paints chunk triangles for the core world and the outer biomes.
//!
//! Split by topic; `TerrainPaint` and `ChunkPaintContext` stay here.

mod biome_colour;
mod outer;
mod paint;

use glam::IVec2;

use crate::biome::registry::BiomeRegistry;
use crate::city::{CityGround, CityLayout};
use crate::ground_paint::GroundPaint;
use crate::lake::LakeLayout;
use crate::metro::MetroWorld;
use crate::noise::GodotNoise;
use crate::rivers::RiverNetwork;
use crate::roads::RoadNetwork;
use crate::settlement::{SettlementConfigData, SettlementSite};
use crate::towns::TownSite;

/// Paints chunk triangles for both the exact core world and outer biomes.
pub struct TerrainPaint {
    paint: GroundPaint,
    hue: GodotNoise,
    patch_broad: GodotNoise,
    patch_fine: GodotNoise,
}

/// Per-chunk context passed to triangle painting so `emit_triangle` stays concise.
pub struct ChunkPaintContext<'a> {
    pub coord: IVec2,
    pub heights: &'a [f32],
    pub forests: &'a [f32],
    pub settlements: &'a [SettlementSite],
    pub config: &'a SettlementConfigData,
    pub city: Option<&'a CityLayout>,
    pub city_ground: Option<&'a CityGround>,
    pub lake: Option<&'a LakeLayout>,
    pub registry: &'a BiomeRegistry,
    pub roads: Option<&'a RoadNetwork>,
    pub rivers: Option<&'a RiverNetwork>,
    pub towns: &'a [TownSite],
    pub metro: Option<&'a MetroWorld>,
    /// The mineral mine pad (MINE-2C): its packed-dirt border is painted.
    pub mine: Option<&'a crate::mine::MinePlacement>,
}
