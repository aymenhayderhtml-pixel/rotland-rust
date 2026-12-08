//! Prop filtering and the town, bridge and signpost props of a chunk.

use glam::{IVec2, Vec2, Vec3};

use crate::generator::WorldGenerator;
use crate::poi::PoiInstance;
use crate::roads::RoadKind;
use crate::scatter::PropInstance;
use crate::towns::BOARDWALK_MODEL;

use super::in_chunk;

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

impl WorldGenerator {
    pub(super) fn keep_scattered_prop(&self, prop: &PropInstance) -> bool {
        let p = Vec2::new(prop.position.x, prop.position.z);
        // Mine: keep the pad and the mouth clear (MINE-2C).
        if self.mine_placement().is_some_and(|m| m.clears_props(p.x, p.y)) {
            return false;
        }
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
        // R101: keep the rail bed clear of scatter too.
        if let Some(dist) = self.rail.distance_to_line(p)
            && dist < self.rail_data.track_half_width_m + ROAD_PROP_CLEAR_M
        {
            return false;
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

    pub(super) fn append_town_contents(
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

    pub(super) fn append_bridge_props(&self, coord: IVec2, props: &mut Vec<PropInstance>) {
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

    pub(super) fn append_signpost_props(&self, coord: IVec2, props: &mut Vec<PropInstance>) {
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

    /// R101: track pieces and station buildings, after clearing the bed and platform of other props.
    pub(super) fn append_rail_contents(&self, coord: IVec2, props: &mut Vec<PropInstance>) {
        if self.rail.is_empty() {
            return;
        }
        let height = |x: f32, z: f32| self.height(x, z);
        let clear = self.rail_data.track_half_width_m + ROAD_PROP_CLEAR_M;
        props.retain(|p| {
            if p.model.starts_with("train_") {
                return true;
            }
            let xz = Vec2::new(p.position.x, p.position.z);
            if self.rail.distance_to_line(xz).is_some_and(|d| d < clear) {
                return false;
            }
            !self.rail.stations().iter().any(|s| s.pos.distance(xz) < 10.0)
        });
        props.extend(crate::rail::track_props_in_chunk(&self.rail, &self.rail_data, coord, &height));
        props.extend(crate::rail::station_props_in_chunk(&self.rail, &self.rail_data, coord, &height));
    }
}
