//! Loot crate spots for a chunk.

use std::collections::HashMap;
use std::sync::OnceLock;

use glam::{IVec2, Vec2};

use crate::generator::WorldGenerator;
use crate::metro::FloorCrateEntry;
use crate::poi::PoiInstance;
use crate::scatter::PropInstance;
use crate::settlement::SettlementGround;

impl WorldGenerator {
    /// Loot crate spots for one chunk, following BuildChunk rules.
    pub fn chunk_crates(&self, coord: IVec2) -> Vec<crate::loot::LootSpot> {
        let (pois, props) = self.chunk_contents(coord);
        self.chunk_crates_from(coord, &pois, &props)
    }

    /// Crate spots for one chunk, reusing already-built POIs and props (R31-03).
    pub fn chunk_crates_from(
        &self,
        coord: IVec2,
        pois: &[PoiInstance],
        props: &[PropInstance],
    ) -> Vec<crate::loot::LootSpot> {
        // R50-11: drop random crates in lake or river water after placing (dry crates keep their ids).
        let placed: Vec<_> = crate::loot::LootPlacer::place(
            self,
            &self.scatter_config,
            &self.poi_config,
            coord,
            props,
            pois,
        )
        .into_iter()
        .filter(|spot| self.loot_spot_is_dry(Vec2::new(spot.position.x, spot.position.z)))
        .collect();
        let mut crates = SettlementGround::remove_crates(&self.settlements, placed, self.config.clear_radius);
        if let Some(lake) = self.lake() {
            crates.extend(crate::lake::island_loot::island_loot_in_chunk(self, lake, coord)); // R50-05
        }
        crates.extend(crate::poi_loot::cabin_crates(self, pois)); // R54-03
        crates.extend(crate::house_interiors::loot_for_pois(self, pois)); // R92
        if let Some(metro) = self.metro_world() {
            let chunk = (coord.x, coord.y);
            let hfn = &|x: f32, z: f32| self.height(x, z);
            crates.extend(crate::metro::metro_loot_in_chunk(
                metro,
                chunk,
                hfn,
                self.seed as u64,
            ));
            crates.extend(crate::metro::places_in_chunk(metro, chunk, hfn).crates);
            crates.extend(crate::metro::army_line_in_chunk(metro, chunk, hfn).crates);
            crates.extend(crate::metro::park::park_in_chunk(metro, chunk, hfn).crates); // R45-05
            crates.extend(crate::metro::stadium::stadium_in_chunk(metro, chunk, hfn).crates); // R45-05
            crates.extend(crate::metro::climb_in_chunk_with(metro, chunk, hfn, &floor_crates_for).crates);
            crates.extend(crate::metro::rooftops_in_chunk(metro, chunk).crates);
            // R46a: subway crates (hall, platform, train), kept by the chunk they stand in.
            let stations = self.subway_stations();
            let tunnels = crate::metro::tunnel::subway_tunnels(&stations); // R46b
            let spots = stations.iter().flat_map(crate::metro::subway_loot::station_loot);
            // R46b: tunnel crates (service rooms and wrecks), same chunk rule.
            let spots = spots.chain(tunnels.iter().flat_map(crate::metro::tunnel_loot::tunnel_loot));
            crates.extend(spots.filter(|c| {
                IVec2::new(
                    (c.position.x / WorldGenerator::CHUNK_SIZE).floor() as i32,
                    (c.position.z / WorldGenerator::CHUNK_SIZE).floor() as i32,
                ) == coord
            }));
        }
        crates
    }
}

pub(super) fn floor_crates_for(model: &str) -> &'static [FloorCrateEntry] {
    static CACHE: OnceLock<HashMap<String, Vec<FloorCrateEntry>>> = OnceLock::new();
    let map = CACHE.get_or_init(|| {
        let path = paths::repo_path("data/climb_floors.json");
        let Ok(raw) = std::fs::read_to_string(&path) else {
            return HashMap::new();
        };
        let Ok(obj) = serde_json::from_str::<HashMap<String, serde_json::Value>>(&raw) else {
            return HashMap::new();
        };
        obj.into_iter()
            .filter(|(_, v)| v.is_array())
            .filter_map(|(k, v)| serde_json::from_value::<Vec<FloorCrateEntry>>(v).ok().map(|list| (k, list)))
            .collect()
    });
    map.get(model).map_or(&[], Vec::as_slice)
}
