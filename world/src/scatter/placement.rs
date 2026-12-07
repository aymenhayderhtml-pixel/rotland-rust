//! Placement of scattered props: rules, attempts, spacing and region filters.

use glam::{IVec2, Vec3};

use crate::biome::BiomeId;
use crate::biome::registry::BiomeRegistry;
use crate::generator::WorldGenerator;
use crate::random::DotnetRandom;

use super::types::{PropInstance, ScatterConfigData, ScatterRule};

#[derive(Clone, Copy)]
enum RegionFilter {
    /// Core-only chunks: matches legacy behaviour without extra `outer` checks.
    Any,
    /// Edge-crossing chunks: accepts only candidates inside `core_radius` (`outer <= 0.0`).
    CoreOnly,
    /// Outer or edge-crossing chunks: accepts only candidates beyond `core_radius` (`outer > 0.0`).
    OuterOnly,
}

pub struct ScatterPlacer;

impl ScatterPlacer {
    const ATTEMPTS_PER_PROP: i32 = 3; // godot: World/ScatterPlacer.cs:13
    pub(super) const COVERAGE_SAMPLES: usize = 8; // godot: World/ScatterPlacer.cs:14
    const GROUND_SINK: f32 = 0.05; // godot: World/ScatterPlacer.cs:16
    pub(super) const SLOPE_STEP: f32 = 1.0; // godot: World/ScatterPlacer.cs:16

    /// Legacy core-only scatter path (forest/plains from `data/scatter.json`).
    pub fn place(
        generator: &WorldGenerator,
        config: &ScatterConfigData,
        coord: IVec2,
    ) -> Vec<PropInstance> {
        let mut rng = DotnetRandom::new(Self::stable_seed(generator.seed(), coord));
        let forest = Self::forest_coverage(generator, coord);
        let mut placed = Vec::new();
        let mut spacing = Vec::new();

        Self::place_rules(
            generator,
            config,
            coord,
            &mut rng,
            BiomeId::Forest,
            config.rules(BiomeId::Forest),
            forest,
            RegionFilter::Any,
            &mut placed,
            &mut spacing,
        );
        Self::place_rules(
            generator,
            config,
            coord,
            &mut rng,
            BiomeId::Plains,
            config.rules(BiomeId::Plains),
            1.0 - forest,
            RegionFilter::Any,
            &mut placed,
            &mut spacing,
        );
        placed
    }

    /// Biome-aware scatter path:
    /// - Chunks fully inside `core_radius` run `Self::place` verbatim (identical RNG order for golden).
    /// - Chunks crossing `core_radius` use today's core rules for candidates inside `core_radius` and
    ///   `BiomeRegistry::get(primary).scatter` for candidates beyond `core_radius`.
    /// - Chunks fully outside `core_radius` use `BiomeRegistry::get(primary).scatter` weighted by each
    ///   biome's share of the 8x8 coverage grid.
    pub fn place_with_registry(
        generator: &WorldGenerator,
        config: &ScatterConfigData,
        registry: &BiomeRegistry,
        coord: IVec2,
    ) -> Vec<PropInstance> {
        if Self::is_core_chunk(generator, coord) {
            return Self::place(generator, config, coord);
        }

        let mut rng = DotnetRandom::new(Self::stable_seed(generator.seed(), coord));
        let (core_forest, core_plains, outer_coverages) = Self::biome_coverages(generator, coord);
        let mut placed = Vec::new();
        let mut spacing = Vec::new();

        if core_forest > 0.0 || core_plains > 0.0 {
            Self::place_rules(
                generator,
                config,
                coord,
                &mut rng,
                BiomeId::Forest,
                config.rules(BiomeId::Forest),
                core_forest,
                RegionFilter::CoreOnly,
                &mut placed,
                &mut spacing,
            );
            Self::place_rules(
                generator,
                config,
                coord,
                &mut rng,
                BiomeId::Plains,
                config.rules(BiomeId::Plains),
                core_plains,
                RegionFilter::CoreOnly,
                &mut placed,
                &mut spacing,
            );
        }

        for biome in BiomeId::ALL {
            let coverage = outer_coverages[biome as usize];
            if coverage <= 0.0 {
                continue;
            }
            let rules = &registry.get(biome).scatter;
            Self::place_rules(
                generator,
                config,
                coord,
                &mut rng,
                biome,
                rules,
                coverage,
                RegionFilter::OuterOnly,
                &mut placed,
                &mut spacing,
            );
        }

        placed
    }

    #[allow(clippy::too_many_arguments)]
    fn place_rules(
        generator: &WorldGenerator,
        config: &ScatterConfigData,
        coord: IVec2,
        rng: &mut DotnetRandom,
        biome: BiomeId,
        rules: &[ScatterRule],
        coverage: f32,
        region: RegionFilter,
        placed: &mut Vec<PropInstance>,
        spacing: &mut Vec<f32>,
    ) {
        if coverage <= 0.0 {
            return;
        }

        for rule in rules {
            if rule.chance < 1.0 && rng.next_double() >= rule.chance as f64 {
                continue;
            }
            let attempts = ((rule.per_chunk as f32
                * Self::ATTEMPTS_PER_PROP as f32
                * coverage)
                .ceil()) as i32;
            let mut accepted = 0;
            for _ in 0..attempts {
                if accepted >= rule.per_chunk {
                    break;
                }
                let x = coord.x as f32 * WorldGenerator::CHUNK_SIZE
                    + (rng.next_double() as f32) * WorldGenerator::CHUNK_SIZE;
                let z = coord.y as f32 * WorldGenerator::CHUNK_SIZE
                    + (rng.next_double() as f32) * WorldGenerator::CHUNK_SIZE;
                if !Self::accepts(generator, config, rule, biome, region, x, z, placed, spacing) {
                    continue;
                }

                let yaw = (rng.next_double() * std::f64::consts::PI * 2.0) as f32;
                let scale =
                    rule.scale[0] + (rng.next_double() as f32) * (rule.scale[1] - rule.scale[0]);
                let ground_y = generator.height(x, z) - Self::GROUND_SINK;
                placed.push(PropInstance::new(
                    &rule.model,
                    Vec3::new(x, ground_y, z),
                    yaw,
                    scale,
                ));
                spacing.push(rule.min_spacing);
                accepted += 1;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn accepts(
        generator: &WorldGenerator,
        config: &ScatterConfigData,
        rule: &ScatterRule,
        biome: BiomeId,
        region: RegionFilter,
        x: f32,
        z: f32,
        placed: &[PropInstance],
        spacing: &[f32],
    ) -> bool {
        match region {
            RegionFilter::Any => {
                if generator.biome(x, z) != biome {
                    return false;
                }
            }
            RegionFilter::CoreOnly => {
                let sample = generator.biome_sample(x, z);
                if sample.outer > 0.0 || sample.primary != biome {
                    return false;
                }
            }
            RegionFilter::OuterOnly => {
                let sample = generator.biome_sample(x, z);
                if sample.outer <= 0.0 || sample.primary != biome {
                    return false;
                }
            }
        }

        let clear = config.spawn_clear_radius;
        if x * x + z * z < clear * clear {
            return false;
        }
        if Self::ground_normal(generator, x, z).y < rule.max_slope {
            return false;
        }

        for (prop, &s) in placed.iter().zip(spacing.iter()) {
            let need = rule.min_spacing.max(s);
            let dx = prop.position.x - x;
            let dz = prop.position.z - z;
            if dx * dx + dz * dz < need * need {
                return false;
            }
        }
        true
    }
}
