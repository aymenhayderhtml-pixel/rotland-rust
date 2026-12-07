//! Chunk coverage sampling: how much of a chunk is core, forest or each outer biome.

use glam::IVec2;

use crate::biome::BiomeId;
use crate::generator::WorldGenerator;

use super::placement::ScatterPlacer;

impl ScatterPlacer {
    /// True when all four corners of the chunk square sit inside `core_radius` (`outer == 0`).
    pub fn is_core_chunk(generator: &WorldGenerator, coord: IVec2) -> bool {
        let origin_x = coord.x as f32 * WorldGenerator::CHUNK_SIZE;
        let origin_z = coord.y as f32 * WorldGenerator::CHUNK_SIZE;
        let max_x = origin_x + WorldGenerator::CHUNK_SIZE;
        let max_z = origin_z + WorldGenerator::CHUNK_SIZE;
        let corners = [
            (origin_x, origin_z),
            (max_x, origin_z),
            (origin_x, max_z),
            (max_x, max_z),
        ];
        corners
            .iter()
            .all(|&(x, z)| generator.biome_sample(x, z).outer <= 0.0)
    }

    pub fn forest_coverage(generator: &WorldGenerator, coord: IVec2) -> f32 {
        let step = WorldGenerator::CHUNK_SIZE / (Self::COVERAGE_SAMPLES as f32);
        let origin_x = coord.x as f32 * WorldGenerator::CHUNK_SIZE;
        let origin_z = coord.y as f32 * WorldGenerator::CHUNK_SIZE;
        let mut forest = 0;
        for j in 0..Self::COVERAGE_SAMPLES {
            for i in 0..Self::COVERAGE_SAMPLES {
                if generator.biome(
                    origin_x + (i as f32 + 0.5) * step,
                    origin_z + (j as f32 + 0.5) * step,
                ) == BiomeId::Forest
                {
                    forest += 1;
                }
            }
        }
        (forest as f32) / ((Self::COVERAGE_SAMPLES * Self::COVERAGE_SAMPLES) as f32)
    }

    /// Samples the 8x8 chunk grid, splitting core samples (`outer <= 0`) from outer samples (`outer > 0`).
    pub(super) fn biome_coverages(generator: &WorldGenerator, coord: IVec2) -> (f32, f32, [f32; BiomeId::ALL.len()]) {
        let step = WorldGenerator::CHUNK_SIZE / (Self::COVERAGE_SAMPLES as f32);
        let origin_x = coord.x as f32 * WorldGenerator::CHUNK_SIZE;
        let origin_z = coord.y as f32 * WorldGenerator::CHUNK_SIZE;
        let mut core_forest = 0u32;
        let mut core_plains = 0u32;
        let mut outer_counts = [0u32; BiomeId::ALL.len()];

        for j in 0..Self::COVERAGE_SAMPLES {
            for i in 0..Self::COVERAGE_SAMPLES {
                let x = origin_x + (i as f32 + 0.5) * step;
                let z = origin_z + (j as f32 + 0.5) * step;
                let sample = generator.biome_sample(x, z);
                if sample.outer <= 0.0 {
                    if sample.primary == BiomeId::Forest {
                        core_forest += 1;
                    } else {
                        core_plains += 1;
                    }
                } else {
                    outer_counts[sample.primary as usize] += 1;
                }
            }
        }

        let total = (Self::COVERAGE_SAMPLES * Self::COVERAGE_SAMPLES) as f32;
        let mut outer_cov = [0.0f32; BiomeId::ALL.len()];
        for (slot, &count) in outer_cov.iter_mut().zip(outer_counts.iter()) {
            *slot = (count as f32) / total;
        }
        ((core_forest as f32) / total, (core_plains as f32) / total, outer_cov)
    }
}
