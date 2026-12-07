//! Building one chunk's ground mesh and finding forest chunks near spawn.

use glam::{IVec2, Vec2, Vec3};

use crate::scatter::ScatterPlacer;
use crate::terrain_paint::ChunkPaintContext;

use super::types::{ChunkGround, WorldGenerator};

impl WorldGenerator {
    /// Builds the flat-shaded mesh triangles and collision heights for one 64 m chunk.
    pub fn build_chunk_ground(&self, coord: IVec2) -> ChunkGround {
        let n = Self::SAMPLES;
        let (ox, oz) = (coord.x as f32 * Self::CHUNK_SIZE, coord.y as f32 * Self::CHUNK_SIZE);
        let mut heights = vec![0.0f32; n * n];
        let mut core_forests = vec![0.0f32; n * n];

        for j in 0..n {
            for i in 0..n {
                let wx = ox + i as f32 * Self::CELL;
                let wz = oz + j as f32 * Self::CELL;
                let (h, _) = self.sample(wx, wz);
                heights[j * n + i] = h;
                core_forests[j * n + i] = self.core_forest_weight(wx, wz);
            }
        }

        let ctx = ChunkPaintContext {
            coord,
            heights: &heights,
            forests: &core_forests,
            settlements: &self.settlements,
            config: &self.config,
            city: self.city.as_ref(),
            city_ground: self.city_ground.as_ref(),
            lake: self.lake.as_ref(),
            registry: &self.biome_registry,
            roads: self.has_outer.then_some(&self.roads),
            rivers: self.has_outer.then_some(&self.rivers),
            towns: &self.towns,
            metro: self.metro.as_ref(),
        };
        let mut triangles = self.paint.build_triangles(&ctx, &|wx, wz| self.biome_sample(wx, wz));
        // Two triangles per cell, cells row by row: triangle t belongs to cell t / 2.
        let holes = self.chunk_subway_holes(coord);
        if let Some(mask) = &holes {
            triangles = triangles
                .into_iter()
                .enumerate()
                .filter(|(t, _)| !mask[t / 2])
                .map(|(_, tri)| tri)
                .collect();
        }
        ChunkGround { coord, heights, triangles, holes }
    }

    /// Densest forest chunk within 300m of spawn, matching BenchmarkPlacement.
    pub fn densest_forest_near(&self, spawn: Vec3) -> IVec2 {
        let sc = IVec2::new(
            (spawn.x / Self::CHUNK_SIZE).floor() as i32,
            (spawn.z / Self::CHUNK_SIZE).floor() as i32,
        );
        let (mut best, mut coord) = (-1, IVec2::ZERO);
        let half = Self::CHUNK_SIZE * 0.5;
        for dx in -5..=5 { // moved: world/src/generator.rs
            for dz in -5..=5 { // moved: world/src/generator.rs
                let cand = sc + IVec2::new(dx, dz);
                let c = Vec2::new(
                    cand.x as f32 * Self::CHUNK_SIZE + half,
                    cand.y as f32 * Self::CHUNK_SIZE + half,
                );
                if (c - Vec2::new(spawn.x, spawn.z)).length() > 300.0 { // moved: world/src/generator.rs
                    continue;
                }
                let trees = ScatterPlacer::place(self, &self.scatter_config, cand)
                    .iter()
                    .filter(|p| p.model.starts_with("tree"))
                    .count() as i32;
                if trees > best {
                    best = trees;
                    coord = cand;
                }
            }
        }
        coord
    }
}
