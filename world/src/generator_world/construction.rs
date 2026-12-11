//! Attaching the city, lake and outer world to a generator, and building from data files.

use glam::Vec2;

use crate::biome::layout::WorldLayout;
use crate::biome::registry::BiomeRegistry;
use crate::city::{CityConfigData, CityGround, CityGroundData, CityLayout};
use crate::generator::WorldGenerator;
use crate::lake::{LakeConfigData, LakeLayout};
use crate::rivers::{RiverNetwork, RiversData};
use crate::roads::{RoadNetwork, RoadsData};
use crate::rail::{RailData, RailHeightField, RailLine};
use crate::towns::{TownsData, place_towns};

use super::defaults::{TOWN_MAX_RELIEF_M, town_sample_points};
use super::road_field::RoadHeightField;

impl WorldGenerator {
    /// The normal way to make a world: reads settlements, scatter, poi, biomes, world_layout,
    /// city, lake, and outer-world towns/rivers/roads from `data_dir`.
    pub fn from_data_dir(seed: i32, data_dir: impl AsRef<std::path::Path>) -> Result<Self, String> {
        let dir = data_dir.as_ref();
        let read = |name: &str| dir.join(name);
        let settlements = crate::settlement::SettlementConfig::load_from_file(read("settlements.json"))
            .map_err(|e| format!("settlements.json: {e}"))?;
        let mut scatter = crate::scatter::ScatterConfig::load_from_file(read("scatter.json"))
            .map_err(|e| format!("scatter.json: {e}"))?;
        // R77: extra forest clutter and Kenney props (the Godot rules above stay as they were)
        if read("scatter_clutter.json").exists() {
            let clutter = crate::scatter::ScatterConfig::load_from_file(read("scatter_clutter.json"))
                .map_err(|e| format!("scatter_clutter.json: {e}"))?;
            scatter.add_forest_clutter(&clutter);
        }
        let mut poi = crate::poi::PoiConfig::load_from_file(read("poi.json"))
            .map_err(|e| format!("poi.json: {e}"))?;
        // V10 D5: landmark POIs join the table (zombies and loot read it); placed in prepare below.
        let landmarks = crate::poi_v10::LandmarkConfig::load_from_file(read("poi_v10.json"))
            .map_err(|e| format!("poi_v10.json: {e}"))?;
        poi.buildings.extend(landmarks.building_defs());
        let biomes_text = std::fs::read_to_string(read("biomes.json"))
            .map_err(|e| format!("biomes.json: {e}"))?;
        let biome_registry = BiomeRegistry::from_json(&biomes_text)
            .map_err(|e| format!("biomes.json: {e}"))?;
        let layout_text = std::fs::read_to_string(read("world_layout.json"))
            .map_err(|e| format!("world_layout.json: {e}"))?;
        let layout_data: crate::biome::layout::WorldLayoutData = serde_json::from_str(&layout_text)
            .map_err(|e| format!("world_layout.json: {e}"))?;

        let mut generator = Self::with_all_configs(
            seed,
            settlements,
            scatter,
            poi,
            biome_registry,
            layout_data,
        );
        let city_path = read("city.json");
        if city_path.exists() {
            let city = CityConfigData::load_from_file(city_path)
                .map_err(|e| format!("city.json: {e}"))?;
            let city_ground_path = read("city_ground.json");
            let ground_cfg = if city_ground_path.exists() {
                Some(
                    CityGroundData::load_from_file(city_ground_path)
                        .map_err(|e| format!("city_ground.json: {e}"))?,
                )
            } else {
                None
            };
            generator.attach_city_with_ground(&city, ground_cfg.as_ref());
        }
        let lake_path = read("lake.json");
        if lake_path.exists() {
            let lake = LakeConfigData::load_from_file(lake_path)
                .map_err(|e| format!("lake.json: {e}"))?;
            generator.attach_lake(&lake);
        }
        let towns_path = read("towns.json");
        let rivers_path = read("rivers.json");
        let roads_path = read("roads.json");
        if towns_path.exists() && rivers_path.exists() && roads_path.exists() {
            let towns_text = std::fs::read_to_string(&towns_path)
                .map_err(|e| format!("towns.json: {e}"))?;
            let towns_data = TownsData::from_json(&towns_text)
                .map_err(|e| format!("towns.json: {e}"))?;
            let rivers_data = RiversData::load_from_file(&rivers_path)
                .map_err(|e| format!("rivers.json: {e}"))?;
            let roads_data = RoadsData::load_from_file(&roads_path)
                .map_err(|e| format!("roads.json: {e}"))?;
            generator.attach_outer_world(&towns_data, &rivers_data, &roads_data);
            let metro_path = read("metro.json");
            if metro_path.exists() {
                let metro_cfg = crate::metro::MetroConfig::load_from_file(&metro_path)
                    .map_err(|e| format!("metro.json: {e}"))?;
                let look = crate::metro::MetroLook::load_from_file(&metro_path)
                    .map_err(|e| format!("metro.json: {e}"))?;
                generator.attach_metro(metro_cfg, look, &roads_data);
            }
            generator.attach_mine();
            generator.attach_bunker();
            generator.attach_sewers();
        }
        crate::poi_v10::prepare(&generator, &landmarks); // V10 D5
        Ok(generator)
    }

    /// Lays out the ruined city around the camp and orients the outer biome layout toward Ashford.
    pub fn attach_city(&mut self, cfg: &CityConfigData) {
        self.attach_city_with_ground(cfg, None);
    }

    pub fn attach_city_with_ground(&mut self, cfg: &CityConfigData, ground_cfg: Option<&CityGroundData>) {
        let camp = self.settlements.first().map_or(Vec2::ZERO, |s| Vec2::new(s.center.x, s.center.z));
        let mut layout = CityLayout::generate(self.seed, camp, cfg, |p| self.forest_weight(p.x, p.y));
        layout.road = vec![camp, layout.entry];
        if let Some(g_cfg) = ground_cfg {
            let cg = CityGround::new(
                self.seed,
                &layout,
                &|x, z| self.raw_height(x, z),
                cfg.max_slope,
                g_cfg.clone(),
            );
            self.city_ground = Some(cg);
        }
        let city_center = layout.origin + Vec2::splat(layout.size * 0.5);
        let to_city = city_center - camp;
        let reference_dir = if to_city.length_squared() > 1e-6 {
            to_city.normalize()
        } else {
            Vec2::X
        };
        self.origin = camp;
        self.layout = WorldLayout::new(&self.layout_data, self.seed, camp, reference_dir);
        self.city = Some(layout);
    }

    /// Attaches the lake & coast opposite the city (or camp if no city).
    pub fn attach_lake(&mut self, cfg: &LakeConfigData) {
        let camp = self.settlements.first().map_or(Vec2::ZERO, |s| Vec2::new(s.center.x, s.center.z));
        let city_center = self.city.as_ref().map(|c| c.origin + Vec2::splat(c.size * 0.5));
        let layout = LakeLayout::generate(self.seed, camp, city_center, cfg, |p| self.raw_height(p.x, p.y));
        self.lake = Some(layout);
    }

    /// Builds outer towns, rivers, roads, and bridge crossings after camp/city/lake/layout exist.
    pub fn attach_outer_world(
        &mut self,
        towns_data: &TownsData,
        rivers_data: &RiversData,
        roads_data: &RoadsData,
    ) {
        let towns = place_towns(
            towns_data,
            &self.layout,
            self.seed,
            self.origin,
            &|center, radius| self.town_relief_ok(center, radius),
        );
        let town_avg_heights: Vec<f32> = towns
            .iter()
            .map(|t| self.town_average_height(t.center, t.radius))
            .collect();
        let rivers = RiverNetwork::build(
            rivers_data,
            &self.layout,
            self.seed,
            self.origin,
            &|x, z| self.raw_height(x, z),
        );
        let roads = RoadNetwork::build(roads_data, &towns, &self.layout, self.seed, self.origin);
        let crossings = rivers.crossings(&roads);
        let base_height = |x: f32, z: f32| {
            let mut h = self.raw_height(x, z);
            let p = Vec2::new(x, z);
            for (town, &avg_h) in towns.iter().zip(&town_avg_heights) {
                if p.distance_squared(town.center) <= town.radius * town.radius {
                    h = avg_h;
                }
            }
            h
        };
        let road_heights = RoadHeightField::build(&roads, &base_height);
        // R101: the rail loop follows the same terrain grading as the roads.
        let rail_data = RailData::load().unwrap_or_else(|_| {
            RailData::from_json(include_str!("../../../data/train.json")).expect("data/train.json must be valid")
        });
        let rail = RailLine::build(&rail_data, &towns, self.origin);
        let rail_heights = RailHeightField::build(&rail, &rail_data, &base_height);

        self.towns = towns;
        self.town_avg_heights = town_avg_heights;
        self.rivers = rivers;
        self.roads = roads;
        self.rail = rail;
        self.rail_heights = rail_heights;
        self.rail_data = rail_data;
        self.crossings = crossings;
        self.road_heights = road_heights;
        self.towns_data = towns_data.clone();
        self.has_outer = true;
    }

    fn town_relief_ok(&self, center: Vec2, radius: f32) -> bool {
        let (mut min_h, mut max_h) = (f32::MAX, f32::MIN);
        for p in town_sample_points(center, radius) {
            let h = self.raw_height(p.x, p.y);
            min_h = min_h.min(h);
            max_h = max_h.max(h);
        }
        (max_h - min_h) < TOWN_MAX_RELIEF_M
    }

    fn town_average_height(&self, center: Vec2, radius: f32) -> f32 {
        let pts = town_sample_points(center, radius);
        let sum: f32 = pts.iter().map(|p| self.raw_height(p.x, p.y)).sum();
        sum / (pts.len() as f32)
    }
}
