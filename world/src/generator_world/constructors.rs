//! Constructors: terrain-only worlds and fully configured generators.

use glam::Vec2;

use crate::biome::layout::{WorldLayout, WorldLayoutData};
use crate::biome::registry::BiomeRegistry;
use crate::generator::WorldGenerator;
use crate::noise::GodotNoise;
use crate::poi::PoiConfigData;
use crate::rivers::RiverNetwork;
use crate::roads::RoadNetwork;
use crate::scatter::ScatterConfigData;
use crate::settlement::{SettlementConfigData, SettlementPlacer};
use crate::terrain_paint::TerrainPaint;
use crate::terrain_shape::TerrainShape;
use crate::towns::TownsData;

use super::defaults::{default_rivers_data, default_roads_data};
use super::road_field::RoadHeightField;

impl WorldGenerator {
    /// Terrain only (empty scatter and POI data). Use `from_data_dir` for the real world.
    pub fn new(seed: i32, config: SettlementConfigData) -> Self {
        Self::with_configs(seed, config, ScatterConfigData::default(), PoiConfigData::default())
    }

    pub fn with_configs(
        seed: i32,
        config: SettlementConfigData,
        scatter_config: ScatterConfigData,
        poi_config: PoiConfigData,
    ) -> Self {
        let biome_registry = BiomeRegistry::load().expect("failed to load data/biomes.json");
        let layout_text = std::fs::read_to_string(paths::repo_path("data/world_layout.json"))
            .expect("failed to read data/world_layout.json");
        let layout_data: WorldLayoutData =
            serde_json::from_str(&layout_text).expect("failed to parse data/world_layout.json");
        Self::with_all_configs(
            seed,
            config,
            scatter_config,
            poi_config,
            biome_registry,
            layout_data,
        )
    }

    pub fn with_all_configs(
        seed: i32,
        config: SettlementConfigData,
        scatter_config: ScatterConfigData,
        poi_config: PoiConfigData,
        biome_registry: BiomeRegistry,
        layout_data: WorldLayoutData,
    ) -> Self {
        // godot: World/WorldGenerator.cs:45
        let biome = GodotNoise::simplex(seed, 0.0025);
        let shape = TerrainShape::new(seed, &biome_registry);
        let paint = TerrainPaint::new(seed);
        let core_radius_sq = layout_data.core_radius * layout_data.core_radius;
        let initial_layout = WorldLayout::new(&layout_data, seed, Vec2::ZERO, Vec2::X);

        let mut world_gen = Self {
            seed,
            config: config.clone(),
            scatter_config,
            poi_config,
            biome_registry,
            layout_data,
            layout: initial_layout,
            origin: Vec2::ZERO,
            core_radius_sq,
            biome,
            shape,
            paint,
            settlements: Vec::new(),
            city: None,
            city_ground: None,
            lake: None,
            towns: Vec::new(),
            town_avg_heights: Vec::new(),
            roads: RoadNetwork::build(&default_roads_data(), &[], &WorldLayout::new(&WorldLayoutData {
                core_radius: 2200.0, // data: world_layout.json core_radius
                blend_band: 400.0,   // data: world_layout.json blend_band
                sectors: Vec::new(),
                sector_blend_deg: 14.0, // data: world_layout.json sector_blend_deg
                warp_deg: 22.0,         // data: world_layout.json warp_deg
                warp_frequency: 0.0004, // data: world_layout.json warp_frequency
                tier_band: 1500.0,      // data: world_layout.json tier_band
                tiers: Vec::new(),
            }, seed, Vec2::ZERO, Vec2::X), seed, Vec2::ZERO),
            road_heights: RoadHeightField::empty(),
            rail: crate::rail::RailLine::empty(),
            rail_heights: crate::rail::RailHeightField::empty(),
            rail_data: crate::rail::RailData::from_json(include_str!("../../../data/train.json"))
                .expect("data/train.json must be valid"),
            rivers: RiverNetwork::from_rivers(&default_rivers_data(), Vec::new()),
            crossings: Vec::new(),
            towns_data: TownsData::load_embedded(),
            has_outer: false,
            metro: None,
            mine: None,
            bunker: None,
            sewers: None,
            cabin_pads_off: false,
            poi_pad: crate::poi_pad::PoiPadConfig::from_repo().expect("failed to load data/poi_pad.json"),
            cabin_cache: std::sync::Mutex::new(std::collections::HashMap::new()),
        };
        let site = SettlementPlacer::find(&world_gen, &config);
        let camp = Vec2::new(site.center.x, site.center.z);
        world_gen.origin = camp;
        world_gen.layout = WorldLayout::new(&world_gen.layout_data, seed, camp, Vec2::X);
        world_gen.settlements = vec![site];
        world_gen
    }
}
