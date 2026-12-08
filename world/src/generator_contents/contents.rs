//! Per-chunk POI and prop contents.

use glam::{IVec2, Vec2, Vec3};

use crate::generator::WorldGenerator;
use crate::poi::{PoiGeometry, PoiInstance, PoiPlacer};
use crate::scatter::{PropInstance, ScatterPlacer};
use crate::settlement::SettlementGround;

use super::crates::floor_crates_for;
use super::in_chunk;

impl WorldGenerator {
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

        self.apply_city_pois(coord, &mut pois);
        self.apply_lake_pois(coord, &mut pois);
        self.apply_island_cabin(coord, &mut pois);

        let mut town_props = Vec::new();
        if self.has_outer {
            pois.retain(|poi| self.town_at(poi.position.x, poi.position.z).is_none());
            self.append_town_contents(coord, &mut pois, &mut town_props);
        }

        // R46a: no scatter on a subway kiosk, shaft or station footprint.
        let subway = self.subway_stations();
        let filtered_props = filter_scattered_props(self, placed_props, &subway);

        let cleared_props = PoiGeometry::remove_cleared(&pois, filtered_props, &self.poi_config);
        let mut props = SettlementGround::remove_props(&self.settlements, cleared_props, self.config.clear_radius);

        self.apply_city_props(coord, &mut props);
        self.apply_lake_props(coord, &mut props);

        if self.has_outer {
            props.extend(town_props);
            self.append_bridge_props(coord, &mut props);
            self.append_signpost_props(coord, &mut props);
            self.append_rail_contents(coord, &mut props);
        }
        props.extend(crate::house_interiors::place_for_pois(&pois));
        if let Some(metro) = self.metro_world() {
            apply_metro_contents(self, metro, coord, &subway, &mut pois, &mut props);
        }

        (pois, props)
    }

    fn apply_city_pois(&self, coord: IVec2, pois: &mut Vec<PoiInstance>) {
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
    }

    fn apply_lake_pois(&self, coord: IVec2, pois: &mut Vec<PoiInstance>) {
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
    }

    fn apply_island_cabin(&self, coord: IVec2, pois: &mut Vec<PoiInstance>) {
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
    }

    fn apply_city_props(&self, coord: IVec2, props: &mut Vec<PropInstance>) {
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
    }

    fn apply_lake_props(&self, coord: IVec2, props: &mut Vec<PropInstance>) {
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
    }
}

fn filter_scattered_props(
    generator: &WorldGenerator,
    placed_props: Vec<PropInstance>,
    subway: &[crate::metro::subway::SubwayStation],
) -> Vec<PropInstance> {
    placed_props
        .into_iter()
        .filter(|prop| generator.keep_scattered_prop(prop))
        .filter(|prop| !crate::metro::subway_props::on_station(subway, prop.position))
        .collect()
}

fn apply_metro_contents(
    generator: &WorldGenerator,
    metro: &crate::metro::MetroWorld,
    coord: IVec2,
    subway: &[crate::metro::subway::SubwayStation],
    pois: &mut Vec<PoiInstance>,
    props: &mut Vec<PropInstance>,
) {
    let height = |x: f32, z: f32| generator.height(x, z);
    props.extend(crate::metro::jam_props_in_chunk(&metro.jam, coord, &height));
    let chunk = (coord.x, coord.y);
    let hfn = &height;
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
    props.extend(generator.metro_safehouse_extras(coord).0); // R44-05
    props.extend(crate::metro::subway_props::subway_props_in_chunk(subway, coord)); // R46a
    let tunnels = crate::metro::tunnel::subway_tunnels(subway); // R46b
    props.extend(crate::metro::tunnel_props::tunnel_props_in_chunk(&tunnels, coord)); // R46b
}
