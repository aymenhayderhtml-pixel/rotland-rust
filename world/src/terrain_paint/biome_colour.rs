//! Biome ground colours: base/alt mix, desert, swamp, snow, slope and peaks.

use glam::Vec3;

use crate::biome::BiomeId;
use crate::biome::layout::BiomeSample;
use crate::biome::registry::BiomeRegistry;
use crate::color::Color;
use crate::ground_paint::GroundPaint;
use crate::math::{lerp, smooth_step};

use super::TerrainPaint;

impl TerrainPaint {
    pub(super) fn biome_colour(
        &self,
        sample: &BiomeSample,
        tri_y: f32,
        normal: Vec3,
        hue_n: f32,
        patch_n: f32,
        registry: &BiomeRegistry,
    ) -> Color {
        let c_primary = self.single_biome_colour(
            sample.primary,
            sample.outer,
            tri_y,
            normal,
            hue_n,
            patch_n,
            registry,
        );
        if sample.blend > 0.0 && sample.secondary != sample.primary {
            let c_secondary = self.single_biome_colour(
                sample.secondary,
                sample.outer,
                tri_y,
                normal,
                hue_n,
                patch_n,
                registry,
            );
            c_primary.lerp(c_secondary, sample.blend)
        } else {
            c_primary
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn single_biome_colour(
        &self,
        id: BiomeId,
        outer: f32,
        tri_y: f32,
        normal: Vec3,
        hue_n: f32,
        patch_n: f32,
        registry: &BiomeRegistry,
    ) -> Color {
        let def = registry.get(id);
        let alt_mix = ((hue_n * 0.6 + patch_n * 0.4) * 0.5 + 0.5).clamp(0.0, 1.0); // new: DECISIONS 2026-11-25
        let mut c = Self::rgb_color(def.ground.base).lerp(Self::rgb_color(def.ground.alt), alt_mix);
        c *= 1.0 + Self::PATCH_BRIGHTNESS * patch_n;

        if id == BiomeId::Desert && patch_n > Self::DESERT_DRY_START {
            let dry = smooth_step(Self::DESERT_DRY_START, Self::DESERT_DRY_FULL, patch_n);
            c = c.lerp(Self::DESERT_DRY_COLOR, dry * Self::DESERT_DRY_STRENGTH);
        }

        if id == BiomeId::Swamp {
            let local_avg = lerp(Self::CORE_AVG_HEIGHT_M, def.height.base, outer);
            if tri_y < local_avg {
                let low = smooth_step(0.0, Self::SWAMP_LOW_DEPTH_M, local_avg - tri_y);
                c *= 1.0 - Self::SWAMP_LOW_DARKEN * low;
            }
        }

        if id == BiomeId::Snow {
            let local_avg = lerp(Self::CORE_AVG_HEIGHT_M, def.height.base, outer);
            if tri_y < local_avg {
                let hollow = smooth_step(0.0, Self::SNOW_HOLLOW_DEPTH_M, local_avg - tri_y);
                c = c.lerp(Self::SNOW_SHADOW, hollow * Self::SNOW_HOLLOW_STRENGTH);
            }
            if normal.z > Self::SNOW_NORTH_START {
                let shadow = smooth_step(Self::SNOW_NORTH_START, Self::SNOW_NORTH_FULL, normal.z);
                c = c.lerp(Self::SNOW_SHADOW, shadow * Self::SNOW_SHADOW_STRENGTH);
            }
        }

        let steep = GroundPaint::steepness(normal.y);
        c = c.lerp(Self::rgb_color(def.ground.slope), steep);

        if let Some(peak_rgb) = def.ground.peak {
            let peak_weight = smooth_step(
                def.ground.peak_height,
                def.ground.peak_height + Self::PEAK_FADE_M,
                tri_y,
            );
            c = c.lerp(Self::rgb_color(peak_rgb), peak_weight);
        }

        c
    }

    fn rgb_color(rgb: [u8; 3]) -> Color {
        Color::new(
            f32::from(rgb[0]) / f32::from(u8::MAX),
            f32::from(rgb[1]) / f32::from(u8::MAX),
            f32::from(rgb[2]) / f32::from(u8::MAX),
            1.0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desert_dry_patches_brighten_and_snow_hollows_tint_blue() {
        let registry = BiomeRegistry::load().expect("load data/biomes.json");
        let paint = TerrainPaint::new(42);

        let desert_base = paint.single_biome_colour(BiomeId::Desert, 1.0, 4.0, Vec3::Y, 0.0, 0.0, &registry);
        let desert_dry = paint.single_biome_colour(BiomeId::Desert, 1.0, 4.0, Vec3::Y, 0.0, 0.8, &registry);
        assert!(desert_dry.r > desert_base.r && desert_dry.g > desert_base.g);

        let snow_flat = paint.single_biome_colour(BiomeId::Snow, 1.0, 10.0, Vec3::Y, 0.0, 0.0, &registry);
        let snow_hollow = paint.single_biome_colour(BiomeId::Snow, 1.0, 0.0, Vec3::Y, 0.0, 0.0, &registry);
        assert!(snow_hollow.b > snow_hollow.r);
        assert!(snow_hollow.r < snow_flat.r);
    }

    #[test]
    fn outer_plains_grass_stays_green_with_patch_variation() {
        let registry = BiomeRegistry::load().expect("load data/biomes.json");
        let paint = TerrainPaint::new(42);
        for p in [-0.9, -0.3, 0.0, 0.4, 0.9] {
            let c = paint.single_biome_colour(BiomeId::Plains, 1.0, 2.0, Vec3::Y, 0.0, p, &registry);
            assert!(c.g > c.r && c.g > c.b, "plains grass must stay green: {c:?}");
        }
    }
}
