use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use glam::{IVec2, Vec2, Vec3};

use crate::generator::WorldGenerator;
use crate::metro::safehouse::{RooftopNpc, safe_house_layout};
use crate::metro::{ClimbBox, ClimbLadder, FloorCrateEntry};
use crate::poi::{PoiGeometry, PoiInstance, PoiPlacer};
use crate::roads::RoadKind;
use crate::scatter::{PropInstance, ScatterPlacer};
use crate::settlement::SettlementGround;
use crate::towns::BOARDWALK_MODEL;

// data: rivers.json bridge_spans_m
const BRIDGE_WOOD_SPAN_M: f32 = 12.0;
// data: rivers.json bridge_spans_m
const BRIDGE_CONCRETE_SPAN_M: f32 = 16.0;
// data: roads.json highway_width
const HIGHWAY_HALF_WIDTH_M: f32 = 4.0;
// data: roads.json trail_width
const TRAIL_HALF_WIDTH_M: f32 = 2.0;
// new: DECISIONS 2026-11-25
const ROAD_PROP_CLEAR_M: f32 = 4.0;

/// Whether the safe house rope ladder is lowered (R44). Chunks built after the call use it;
/// the play side reloads the chunks around the roof when it changes.
static SAFEHOUSE_LADDER_DOWN: AtomicBool = AtomicBool::new(false);

#[inline]
fn in_chunk(p: Vec2, coord: IVec2) -> bool {
    let cx = (p.x / WorldGenerator::CHUNK_SIZE).floor() as i32;
    let cy = (p.y / WorldGenerator::CHUNK_SIZE).floor() as i32;
    cx == coord.x && cy == coord.y
}

impl WorldGenerator {
    /// Sets the safe house rope ladder state for chunks built from now on (R44).
    pub fn set_safehouse_ladder_down(down: bool) {
        SAFEHOUSE_LADDER_DOWN.store(down, Ordering::Relaxed);
    }

    /// POIs and props for one chunk, following BuildChunk rules.
    pub fn chunk_contents(&self, coord: IVec2) -> (Vec<PoiInstance>, Vec<PropInstance>) {
        let placed_pois = PoiPlacer::place(self, &self.poi_config, coord);
        let mut pois = SettlementGround::remove_pois(
            &self.settlements,
            placed_pois,
            &self.poi_config,
            self.config.clear_radius,
        );
        let placed_props =
            ScatterPlacer::place_with_registry(self, &self.scatter_config, &self.biome_registry, coord);

        if let Some(city) = self.city() {
            pois.retain(|poi| !city.contains(Vec2::new(poi.position.x, poi.position.z)));
            for (idx, lot) in city.lots.iter().enumerate() {
                if in_chunk(lot.center, coord) {
                    let y = self.height(lot.center.x, lot.center.y);
                    pois.push(PoiInstance::new(
                        format!("city_{idx}"),
                        &lot.building_id,
                        Vec3::new(lot.center.x, y, lot.center.y),
                        lot.yaw,
                    ));
                }
            }
        }

        if let Some(lake) = self.lake() {
            pois.retain(|poi| {
                let p = Vec2::new(poi.position.x, poi.position.z);
                !lake.contains_region(p) || lake.shore_distance(p) > lake.config.beach_width + 10.0
            });
            for (idx, lot) in lake.village_lots.iter().enumerate() {
                if in_chunk(lot.center, coord) {
                    let y = self.height(lot.center.x, lot.center.y);
                    pois.push(PoiInstance::new(
                        format!("lake_village_{idx}"),
                        &lot.building_id,
                        Vec3::new(lot.center.x, y, lot.center.y),
                        lot.yaw,
                    ));
                }
            }
        }

        // R50-05: the island cabin is a fixed POI at the island centre (same pattern as the lake village).
        if let Some(lake) = self.lake()
            && let Some(island) = lake.island.as_ref()
        {
            let (at, yaw) = crate::lake::island_spots::cabin_placement(lake, island);
            if crate::lake::island_spots::chunk_of(at) == coord {
                let y = self.height(at.x, at.y);
                let cabin = crate::lake::island_content::island_content();
                pois.push(
                    PoiInstance::new("island_cabin", &cabin.cabin_poi, Vec3::new(at.x, y, at.y), yaw)
                        .with_loot_table("cabin"), // data: poi.json cabin lootTable
                );
            }
        }

        let mut town_props = Vec::new();
        if self.has_outer {
            pois.retain(|poi| self.town_at(poi.position.x, poi.position.z).is_none());
            self.append_town_contents(coord, &mut pois, &mut town_props);
        }

        // R46a: no scatter on a subway kiosk, shaft or station footprint.
        let subway = self.subway_stations();
        let filtered_props: Vec<PropInstance> = placed_props
            .into_iter()
            .filter(|prop| self.keep_scattered_prop(prop))
            .filter(|prop| !crate::metro::subway_props::on_station(&subway, prop.position))
            .collect();

        let cleared_props = PoiGeometry::remove_cleared(&pois, filtered_props, &self.poi_config);
        let mut props = SettlementGround::remove_props(&self.settlements, cleared_props, self.config.clear_radius);

        if let Some(city) = self.city() {
            let city_props = crate::city::place::place_street_props(self, city, coord);
            for cp in city_props {
                let clear = !props.iter().any(|p| {
                    let dx = p.position.x - cp.position.x;
                    let dz = p.position.z - cp.position.z;
                    dx * dx + dz * dz < 3.0 * 3.0 - 1e-4
                });
                if clear {
                    props.push(cp);
                }
            }
        }

        if let Some(lake) = self.lake() {
            let lake_props = crate::lake::place::place_lake_props(self, lake, coord);
            for lp in lake_props {
                let clear = !props.iter().any(|p| {
                    let dx = p.position.x - lp.position.x;
                    let dz = p.position.z - lp.position.z;
                    dx * dx + dz * dz < 2.0 * 2.0 - 1e-4
                });
                if clear {
                    props.push(lp);
                }
            }
        }

        if self.has_outer {
            props.extend(town_props);
            self.append_bridge_props(coord, &mut props);
            self.append_signpost_props(coord, &mut props);
        }
        props.extend(crate::house_interiors::place_for_pois(&pois));
        if let Some(metro) = self.metro_world() {
            props.extend(crate::metro::jam_props_in_chunk(&metro.jam, coord, &|x, z| self.height(x, z)));
            let chunk = (coord.x, coord.y);
            let hfn = &|x: f32, z: f32| self.height(x, z);
            props.extend(crate::metro::overgrowth_props_in_chunk(metro, chunk, hfn)); // R40-01
            props.extend(crate::metro::damage_props_in_chunk(metro, chunk, hfn));     // R40-03
            props.extend(crate::metro::traces_props_in_chunk(metro, chunk, hfn));     // R40-06
            props.extend(crate::metro::life_props_in_chunk(metro, chunk, hfn));       // R41-03
            let places = crate::metro::places_in_chunk(metro, chunk, hfn);
            pois.extend(places.pois);
            props.extend(places.props);
            let army_line = crate::metro::army_line_in_chunk(metro, chunk, hfn);
            pois.extend(army_line.pois);
            props.extend(army_line.props);
            // R45: the wild park and the stadium are props only (no POIs).
            props.extend(crate::metro::park::park_in_chunk(metro, chunk, hfn).props);
            props.extend(crate::metro::stadium::stadium_in_chunk(metro, chunk, hfn).props);
            let climb = crate::metro::climb_in_chunk_with(metro, chunk, hfn, &floor_crates_for);
            pois.extend(climb.pois);
            props.extend(climb.props);
            let rooftops = crate::metro::rooftops_in_chunk(metro, chunk);
            pois.extend(rooftops.pois);
            props.extend(rooftops.props);
            props.extend(self.metro_safehouse_extras(coord).0); // R44-05
            props.extend(crate::metro::subway_props::subway_props_in_chunk(&subway, coord)); // R46a
            let tunnels = crate::metro::tunnel::subway_tunnels(&subway); // R46b
            props.extend(crate::metro::tunnel_props::tunnel_props_in_chunk(&tunnels, coord)); // R46b
        }

        (pois, props)
    }

    /// The safe house props (shack, bed, chest, sign, rope) and the rooftop camp props and people
    /// for one chunk (R44). The people are also returned, for the trader's [E] prompt.
    pub fn metro_safehouse_extras(&self, coord: IVec2) -> (Vec<PropInstance>, Vec<RooftopNpc>) {
        let Some(metro) = self.metro_world() else {
            return (Vec::new(), Vec::new());
        };
        let Some(layout) = safe_house_layout() else {
            return (Vec::new(), Vec::new());
        };
        let chunk = (coord.x, coord.y);
        let hfn = &|x: f32, z: f32| self.height(x, z);
        let down = SAFEHOUSE_LADDER_DOWN.load(Ordering::Relaxed);
        let mut props = crate::metro::safehouse::safehouse_in_chunk(metro, layout, chunk, hfn, down).props;
        let (camp, npcs) = crate::metro::safehouse::rooftop_camp_in_chunk(metro, layout, chunk);
        props.extend(camp.props);
        // The rooftop people are not props: the play side draws them as animated figures (camp_npcs).
        (props, npcs)
    }

    /// The home camp's travel point (R44-05): the camp's respawn point. No prop is placed here
    /// (a sign would change the camp chunk that the city tests compare).
    pub fn home_sign_pos(&self) -> Option<Vec3> {
        let site = self.settlements().first()?;
        Some(site.respawn_point(self.config()))
    }

    /// Extra ladders and box colliders for New Halden's climbable towers and rooftop bridges.
    pub fn metro_climb_extras(&self, coord: IVec2) -> (Vec<ClimbLadder>, Vec<ClimbBox>) {
        let Some(metro) = self.metro_world() else {
            return (Vec::new(), Vec::new());
        };
        let chunk = (coord.x, coord.y);
        let hfn = &|x: f32, z: f32| self.height(x, z);
        let climb = crate::metro::climb_in_chunk(metro, chunk, hfn);
        let rooftops = crate::metro::rooftops_in_chunk(metro, chunk);
        let mut ladders = climb.ladders;
        ladders.extend(rooftops.ladders);
        let mut boxes = climb.boxes;
        boxes.extend(rooftops.boxes);
        (ladders, boxes)
    }

    fn keep_scattered_prop(&self, prop: &PropInstance) -> bool {
        let p = Vec2::new(prop.position.x, prop.position.z);
        if let Some(metro) = self.metro_world() {
            // New Halden: no scatter on its streets, in its tower footprints, on the highway, or in the stadium.
            // Lots and parks inside the square keep their scatter.
            if metro.layout.site.contains_square(p)
                && (metro.layout.street_at(p).is_some()
                    || metro.in_tower_footprint(p)
                    || crate::metro::places_floor::in_place_building(&metro.layout, p)
                    || crate::metro::stadium::in_stadium_clear(&metro.layout, p))
            {
                return false;
            }
            if metro.highway_field.surface_weight(p) > 0.0 {
                return false;
            }
        }
        if let Some(city) = self.city()
            && city.contains(p)
        {
            let is_park = city.district_at(p) == Some(crate::city::District::Park);
            let on_street = city.street_at(p).is_some();
            return is_park
                && !on_street
                && (prop.is_tree() || crate::city::place::is_ground_cover(&prop.model));
        }
        if let Some(lake) = self.lake()
            && let Some(island) = lake.island.as_ref()
            && island.shore_distance(p) > 0.0
            && !crate::city::place::is_ground_cover(&prop.model)
        {
            return false; // R50-05: the island's own props (lake/island_place.rs) replace the scatter
        }
        if let Some(lake) = self.lake()
            && lake.contains_region(p)
            && lake.shore_distance(p) < 0.0
        {
            return false;
        }
        if !self.has_outer || self.in_core_radius(p.x, p.y) {
            return true;
        }
        if let Some((dist, kind)) = self.roads.distance_to_road(p) {
            let half_w = match kind {
                RoadKind::Highway => HIGHWAY_HALF_WIDTH_M,
                RoadKind::Trail => TRAIL_HALF_WIDTH_M,
            };
            if dist < half_w + ROAD_PROP_CLEAR_M {
                return false;
            }
        }
        if self.rivers.water_at(p.x, p.y).is_some() {
            return false;
        }
        if let Some(town) = self.town_at(p.x, p.y) {
            if town.lots.iter().any(|lot| lot.contains_point(p)) {
                return false;
            }
            // Keep the town's main street (painted through the centre) clear too.
            let right = Vec2::new(-town.street_dir.y, town.street_dir.x);
            if (p - town.center).dot(right).abs() < HIGHWAY_HALF_WIDTH_M + ROAD_PROP_CLEAR_M {
                return false;
            }
        }
        true
    }

    fn append_town_contents(
        &self,
        coord: IVec2,
        pois: &mut Vec<PoiInstance>,
        props: &mut Vec<PropInstance>,
    ) {
        for town in &self.towns {
            for (idx, lot) in town.lots.iter().enumerate() {
                if !in_chunk(lot.pos, coord) {
                    continue;
                }
                let y = self.height(lot.pos.x, lot.pos.y);
                if lot.building == BOARDWALK_MODEL {
                    props.push(PropInstance::new(
                        &lot.building,
                        Vec3::new(lot.pos.x, y, lot.pos.y),
                        lot.yaw,
                        1.0,
                    ));
                } else {
                    pois.push(
                        PoiInstance::new(
                            format!("town_{}_{idx}", town.key),
                            &lot.building,
                            Vec3::new(lot.pos.x, y, lot.pos.y),
                            lot.yaw,
                        )
                        .with_loot_table(&lot.loot_table),
                    );
                    if !crate::house_interiors::has_building(&lot.building) {
                        props.extend(
                            crate::towns::interior::place(lot, &self.towns_data, self.seed)
                                .into_iter()
                                .map(|mut p| {
                                    p.position.y += y;
                                    p
                                }),
                        );
                    }
                }
            }
            props.extend(crate::towns::clutter::place_in_chunk(
                town,
                coord,
                self.seed,
                |x, z| self.height(x, z),
                |p| self.roads.distance_to_road(p),
            ));
        }
    }

    fn append_bridge_props(&self, coord: IVec2, props: &mut Vec<PropInstance>) {
        for &(pos, road_yaw, span) in &self.crossings {
            if !in_chunk(pos, coord) {
                continue;
            }
            let is_highway = self
                .roads
                .distance_to_road(pos)
                .is_some_and(|(_, kind)| kind == RoadKind::Highway);
            let (model, base_span) = if is_highway {
                ("bridge_concrete", BRIDGE_CONCRETE_SPAN_M)
            } else {
                ("bridge_wood", BRIDGE_WOOD_SPAN_M)
            };
            let y = self
                .road_heights
                .road_height_at(pos.x, pos.y)
                .unwrap_or_else(|| self.raw_height(pos.x, pos.y));
            props.push(PropInstance::new(
                model,
                Vec3::new(pos.x, y, pos.y),
                road_yaw,
                span / base_span,
            ));
        }
    }

    fn append_signpost_props(&self, coord: IVec2, props: &mut Vec<PropInstance>) {
        for &th in self.roads.trailheads() {
            if !in_chunk(th, coord) {
                continue;
            }
            let dir = (th - self.origin).normalize_or_zero();
            let yaw = (-dir.x).atan2(-dir.y);
            let y = self.height(th.x, th.y);
            props.push(PropInstance::new("signpost", Vec3::new(th.x, y, th.y), yaw, 1.0));
        }
    }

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

fn floor_crates_for(model: &str) -> &'static [FloorCrateEntry] {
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
