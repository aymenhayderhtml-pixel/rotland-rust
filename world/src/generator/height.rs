//! Height sampling: terrain shape, outer-world blending, roads, water and cabin pads.

use std::sync::Arc;

use glam::{IVec2, Vec2};

use crate::biome::BiomeId;
use crate::biome::layout::BiomeSample;
use crate::math::{lerp, smooth_step};
use crate::poi::{PoiInstance, PoiPlacer};
use crate::poi_pad::{CABIN_ID, pad_blend, pad_reach};

use super::types::WorldGenerator;

// new: DECISIONS 2026-11-25
const TOWN_EDGE_BLEND_M: f32 = 30.0;
// new: DECISIONS 2026-11-25
const BRIDGE_APPROACH_PAD_M: f32 = 3.0;

impl WorldGenerator {
    pub fn sample(&self, x: f32, z: f32) -> (f32, f32) {
        self.sample_with_pads(x, z, true)
    }

    /// Height with no POI cabin pads. POI placement reads this, so a pad never moves a POI.
    pub fn height_unpadded(&self, x: f32, z: f32) -> f32 {
        self.sample_with_pads(x, z, false).0
    }

    fn sample_with_pads(&self, x: f32, z: f32, pads: bool) -> (f32, f32) {
        let core_fw = self.core_forest_weight(x, z);
        let sample = if self.in_core_radius(x, z) {
            BiomeSample {
                primary: if core_fw > 0.5 { BiomeId::Forest } else { BiomeId::Plains },
                secondary: if core_fw > 0.5 { BiomeId::Forest } else { BiomeId::Plains },
                blend: 0.0,
                outer: 0.0,
                tier: 0,
            }
        } else {
            self.layout.sample(x, z)
        };
        let mut height = self.shape.sample_height(
            x,
            z,
            core_fw,
            &sample,
            &self.biome_registry,
            &self.settlements,
            &self.config,
            self.city.as_ref(),
            self.city_ground.as_ref(),
            self.lake.as_ref(),
            &|rx, rz| self.raw_height(rx, rz),
        );
        if self.has_outer && sample.outer > 0.0 {
            height = self.apply_outer_height(x, z, height);
        }
        if pads && !self.cabin_pads_off {
            height = self.cabin_pad(x, z, height);
        }
        if let Some(mine) = &self.mine {
            height = mine.flatten(x, z, height);
        }
        let forest = if sample.outer <= 0.0 {
            core_fw
        } else {
            let outer_fw = if sample.primary == BiomeId::Forest { 1.0 } else { 0.0 };
            lerp(core_fw, outer_fw, sample.outer)
        };
        (height, forest)
    }

    fn apply_outer_height(&self, x: f32, z: f32, mut h: f32) -> f32 {
        let p = Vec2::new(x, z);
        for (town, &avg_h) in self.towns.iter().zip(&self.town_avg_heights) {
            let d = p.distance(town.center);
            if d < town.radius + TOWN_EDGE_BLEND_M {
                let t = if d <= town.radius {
                    0.0
                } else {
                    smooth_step(town.radius, town.radius + TOWN_EDGE_BLEND_M, d)
                };
                h = lerp(avg_h, h, t);
            }
        }

        h = self.apply_rail_bed(x, z, h);
        h = self.apply_roads_and_water(x, z, h);
        if let Some(m) = &self.metro {
            h = m.highway_field.flatten(h, p);
            h = m.layout.flatten(h, p);
        }
        h
    }

    /// R101: grades the strip under the rail track (roads win at a crossing). The cut/fill is capped
    /// so the edge blend never makes a steep step in the terrain.
    fn apply_rail_bed(&self, x: f32, z: f32, h: f32) -> f32 {
        match self.rail_heights.sample(x, z) {
            Some((rail_h, w)) => {
                let cap = self.rail_data.max_bed_offset_m;
                h + (rail_h - h).clamp(-cap, cap) * w
            }
            None => h,
        }
    }

    /// Bridges, roads and river banks on top of the (town-blended) height.
    fn apply_roads_and_water(&self, x: f32, z: f32, mut h: f32) -> f32 {
        let p = Vec2::new(x, z);
        let at_bridge = self.crossings.iter().any(|(cp, _, span)| {
            let r = span * 0.5 + BRIDGE_APPROACH_PAD_M;
            p.distance_squared(*cp) <= r * r
        });
        let in_water = self.rivers.water_at(x, z).is_some();

        if at_bridge {
            if in_water {
                if let Some((bed, blend)) = self.rivers.carve(x, z) {
                    h = lerp(h, bed, blend);
                }
            } else if let Some((road_h, w)) = self.road_heights.sample(x, z) {
                h = lerp(h, road_h, w);
            }
            return h;
        }

        if let Some((road_h, w)) = self.road_heights.sample(x, z) {
            h = lerp(h, road_h, w);
        }
        if let Some((bed, blend)) = self.rivers.carve(x, z) {
            h = lerp(h, bed, blend);
        }
        h
    }

    pub fn height(&self, x: f32, z: f32) -> f32 { self.sample(x, z).0 }

    /// R54-02: flat pad under the POI cabins near `(x, z)`, blended to `raw` outside.
    fn cabin_pad(&self, x: f32, z: f32, raw: f32) -> f32 {
        let Some(def) = self.poi_config.get(CABIN_ID) else {
            return raw;
        };
        let reach = pad_reach(def, &self.poi_pad);
        let chunk = IVec2::new(
            (x / Self::CHUNK_SIZE).floor() as i32,
            (z / Self::CHUNK_SIZE).floor() as i32,
        );
        let fx = x - chunk.x as f32 * Self::CHUNK_SIZE;
        let fz = z - chunk.y as f32 * Self::CHUNK_SIZE;
        let mut height = raw;
        for dz in -1..=1 {
            for dx in -1..=1 {
                // Only neighbours within the pad's reach of this point can hold a cabin that matters.
                let near_x = dx == 0 || (dx < 0 && fx < reach) || (dx > 0 && fx > Self::CHUNK_SIZE - reach);
                let near_z = dz == 0 || (dz < 0 && fz < reach) || (dz > 0 && fz > Self::CHUNK_SIZE - reach);
                if !(near_x && near_z) {
                    continue;
                }
                let cabins = self.cabins_in_chunk(chunk + IVec2::new(dx, dz));
                height = pad_blend(height, x, z, cabins.as_slice(), def, &self.poi_pad);
            }
        }
        height
    }

    /// Cabins placed in chunk `coord`, cached. Placement reads only unpadded heights, so no cycle.
    fn cabins_in_chunk(&self, coord: IVec2) -> Arc<Vec<PoiInstance>> {
        if let Some(hit) = self.cabin_cache.lock().expect("cabin cache lock").get(&coord) {
            return Arc::clone(hit);
        }
        let cabins: Vec<PoiInstance> = PoiPlacer::place(self, &self.poi_config, coord)
            .into_iter()
            .filter(|p| p.building_id == CABIN_ID)
            .collect();
        let cabins = Arc::new(cabins);
        self.cabin_cache
            .lock()
            .expect("cabin cache lock")
            .insert(coord, Arc::clone(&cabins));
        cabins
    }

    pub fn raw_height(&self, x: f32, z: f32) -> f32 {
        let core_fw = self.core_forest_weight(x, z);
        if self.in_core_radius(x, z) {
            return self.shape.raw_core_height(x, z, core_fw);
        }
        let sample = self.layout.sample(x, z);
        self.shape.raw_height(x, z, core_fw, &sample, &self.biome_registry)
    }

    pub fn forest_weight(&self, x: f32, z: f32) -> f32 {
        let core_fw = self.core_forest_weight(x, z);
        if self.in_core_radius(x, z) {
            return core_fw;
        }
        let sample = self.layout.sample(x, z);
        if sample.outer <= 0.0 {
            core_fw
        } else {
            let outer_fw = if sample.primary == BiomeId::Forest { 1.0 } else { 0.0 };
            lerp(core_fw, outer_fw, sample.outer)
        }
    }

    pub fn biome(&self, x: f32, z: f32) -> BiomeId {
        self.biome_sample(x, z).primary
    }
}
