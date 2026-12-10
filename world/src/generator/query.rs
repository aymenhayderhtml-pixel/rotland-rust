//! Biome, radius and lookup queries on the generator.

use glam::{IVec2, Vec2, Vec3};

use crate::biome::BiomeId;
use crate::biome::layout::{BiomeSample, WorldLayout};
use crate::biome::registry::BiomeRegistry;
use crate::city::{CityGround, CityLayout};
use crate::color::Color;
use crate::lake::LakeLayout;
use crate::math::smooth_step;
use crate::poi::{PoiConfigData, PoiGeometry, PoiInstance, PoiPlacer};
use crate::rivers::RiverNetwork;
use crate::roads::RoadNetwork;
use crate::scatter::ScatterConfigData;
use crate::settlement::{SettlementConfigData, SettlementSite};
use crate::towns::TownSite;

use super::types::WorldGenerator;

impl WorldGenerator {
    // godot: World/WorldGenerator.cs:16
    pub const CHUNK_SIZE: f32 = 64.0;
    // godot: World/WorldGenerator.cs:17
    pub const CELL: f32 = 2.0;
    // godot: World/WorldGenerator.cs:18
    pub const SAMPLES: usize = 33;
    // godot: World/WorldGenerator.cs:19
    pub const CELLS: usize = Self::SAMPLES - 1;

    // godot: World/WorldGenerator.cs:26
    pub const PLAINS_GRASS: Color = Color::new(93.0 / 255.0, 136.0 / 255.0, 54.0 / 255.0, 1.0); // moved: world/src/generator.rs
    // godot: World/WorldGenerator.cs:27
    pub const FOREST_GRASS: Color = Color::new(63.0 / 255.0, 106.0 / 255.0, 44.0 / 255.0, 1.0); // moved: world/src/generator.rs

    pub fn seed(&self) -> i32 { self.seed }
    pub fn settlements(&self) -> &[SettlementSite] { &self.settlements }
    pub fn config(&self) -> &SettlementConfigData { &self.config }
    pub fn scatter_config(&self) -> &ScatterConfigData { &self.scatter_config }
    pub fn poi_config(&self) -> &PoiConfigData { &self.poi_config }
    pub fn biome_registry(&self) -> &BiomeRegistry { &self.biome_registry }
    pub fn world_layout(&self) -> &WorldLayout { &self.layout }
    pub fn city(&self) -> Option<&CityLayout> { self.city.as_ref() }
    pub fn city_ground(&self) -> Option<&CityGround> { self.city_ground.as_ref() }
    pub fn lake(&self) -> Option<&LakeLayout> { self.lake.as_ref() }
    pub fn towns(&self) -> &[TownSite] { &self.towns }
    pub fn roads(&self) -> &RoadNetwork { &self.roads }
    /// R101: the rail loop through the outer towns.
    pub fn rail(&self) -> &crate::rail::RailLine { &self.rail }
    pub fn rivers(&self) -> &RiverNetwork { &self.rivers }
    /// MINE-2A: where the mineral mine stands (None when the world has no mine).
    pub fn mine_site(&self) -> Option<&crate::mine::MineSite> { self.mine.as_ref().map(|m| &m.site) }
    /// MINE-2A: the mine's layout data and site.
    pub fn mine_placement(&self) -> Option<&crate::mine::MinePlacement> { self.mine.as_ref() }
    /// V10 W4B: the Sector 4 Bunker's layout data and hatch site.
    pub fn bunker_placement(&self) -> Option<&crate::bunker::BunkerPlacement> { self.bunker.as_ref() }
    /// V10 W5 W4C: the New Halden Sewers' layout data and manhole site.
    pub fn sewer_placement(&self) -> Option<&crate::sewers::SewerPlacement> { self.sewers.as_ref() }

    /// Returns the town whose circular radius contains `(x, z)`, if any.
    pub fn town_at(&self, x: f32, z: f32) -> Option<&TownSite> {
        let p = Vec2::new(x, z);
        self.towns.iter().find(|t| t.contains_point(p))
    }

    /// True when `(x, z)` lies inside any town building lot or POI building footprint.
    pub fn indoors(&self, x: f32, z: f32) -> bool {
        let p = Vec2::new(x, z);
        if self.towns.iter().any(|t| t.contains_point(p) && t.indoors(p)) {
            return true;
        }
        let coord = IVec2::new(
            (x / Self::CHUNK_SIZE).floor() as i32,
            (z / Self::CHUNK_SIZE).floor() as i32,
        );
        let placed = PoiPlacer::place(self, &self.poi_config, coord);
        if PoiGeometry::is_in_any_lot(&placed, &self.poi_config, x, z, 0.0) {
            return true;
        }
        if let Some(city) = self.city()
            && city.contains(p)
        {
            for (idx, lot) in city.lots.iter().enumerate() {
                let poi = PoiInstance::new(
                    format!("city_{idx}"),
                    &lot.building_id,
                    Vec3::new(lot.center.x, 0.0, lot.center.y),
                    lot.yaw,
                );
                if let Some(def) = self.poi_config.get(&poi.building_id)
                    && PoiGeometry::contains(&poi, def, x, z, 0.0)
                {
                    return true;
                }
            }
        }
        false
    }

    #[inline]
    pub(crate) fn in_core_radius(&self, x: f32, z: f32) -> bool {
        let dx = x - self.origin.x;
        let dz = z - self.origin.y;
        dx * dx + dz * dz <= self.core_radius_sq
    }

    #[inline]
    pub(crate) fn core_forest_weight(&self, x: f32, z: f32) -> f32 {
        // godot: World/WorldGenerator.cs:209
        let b = self.biome.get_noise_2d(x, z) * 0.5 + 0.5;
        smooth_step(0.45, 0.6, b) // godot: World/WorldGenerator.cs:209
    }

    #[inline]
    fn core_biome_sample(&self, x: f32, z: f32) -> BiomeSample {
        let primary = if self.core_forest_weight(x, z) > 0.5 {
            BiomeId::Forest
        } else {
            BiomeId::Plains
        };
        BiomeSample {
            primary,
            secondary: primary,
            blend: 0.0,
            outer: 0.0,
            tier: 0,
        }
    }

    /// Full biome sample: exact legacy Plains/Forest in the core, sector layout outside.
    pub fn biome_sample(&self, x: f32, z: f32) -> BiomeSample {
        if self.in_core_radius(x, z) {
            return self.core_biome_sample(x, z);
        }
        let sample = self.layout.sample(x, z);
        if sample.outer <= 0.0 {
            return self.core_biome_sample(x, z);
        }
        // Inner half of the blend band: the home biome still wins (so props, zombies and the
        // banner switch midway through the fade, not at its first metre).
        if sample.outer < 0.5 {
            let core = self.core_biome_sample(x, z);
            return BiomeSample { secondary: sample.primary, blend: sample.outer, ..sample_with(core, sample) };
        }
        sample
    }

    /// Danger tier: 0 inside the core, 1..=5 in outer rings.
    pub fn tier(&self, x: f32, z: f32) -> u8 {
        if self.in_core_radius(x, z) {
            0
        } else {
            self.layout.sample(x, z).tier
        }
    }

    /// Turns the cabin pads off, to compare terrain with the Godot dump.
    pub fn disable_cabin_pads(&mut self) {
        self.cabin_pads_off = true;
    }
}

/// The core sample's biome, with the outer sample's `outer` and `tier`.
fn sample_with(core: BiomeSample, outer: BiomeSample) -> BiomeSample {
    BiomeSample { outer: outer.outer, tier: outer.tier, ..core }
}
