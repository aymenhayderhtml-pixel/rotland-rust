//! Triangle emission and the paint constants.

use glam::{IVec2, Vec3};

use crate::biome::layout::BiomeSample;
use crate::color::Color;
use crate::generator::{GroundTriangle, WorldGenerator};
use crate::ground_paint::GroundPaint;
use crate::noise::GodotNoise;
use crate::settlement::SettlementGround;

use super::{ChunkPaintContext, TerrainPaint};

impl TerrainPaint {
    // godot: World/WorldGenerator.cs:23
    pub(super) const BRIGHTNESS_JITTER: f32 = 0.06;
    // godot: World/WorldGenerator.cs:25
    pub(super) const HUE_SHIFT: f32 = 0.08;
    // new: DECISIONS 2026-11-25
    pub(super) const PEAK_FADE_M: f32 = 6.0;
    // new: DECISIONS 2026-11-25
    pub(super) const SNOW_NORTH_START: f32 = 0.3;
    // new: DECISIONS 2026-11-25
    pub(super) const SNOW_NORTH_FULL: f32 = 0.75;
    // new: DECISIONS 2026-11-25
    pub(super) const SNOW_SHADOW_STRENGTH: f32 = 0.75;
    // new: DECISIONS 2026-11-25
    pub(super) const SNOW_SHADOW: Color = Color::new(176.0 / 255.0, 196.0 / 255.0, 222.0 / 255.0, 1.0);
    // new: DECISIONS 2026-11-25
    pub(super) const SWAMP_LOW_DEPTH_M: f32 = 1.5;
    // new: DECISIONS 2026-11-25
    pub(super) const SWAMP_LOW_DARKEN: f32 = 0.42;
    // new: DECISIONS 2026-11-25
    pub(super) const CORE_AVG_HEIGHT_M: f32 = 3.5;
    // data: city_ground.json asphalt
    pub(super) const ASPHALT: Color = Color::new(50.0 / 255.0, 50.0 / 255.0, 52.0 / 255.0, 1.0);
    // data: city_ground.json dirt
    pub(super) const PACKED_DIRT: Color = Color::new(110.0 / 255.0, 86.0 / 255.0, 56.0 / 255.0, 1.0);
    // data: roads.json highway_width
    pub(super) const HIGHWAY_HALF_WIDTH_M: f32 = 4.0;
    // data: roads.json trail_width
    pub(super) const TRAIL_HALF_WIDTH_M: f32 = 2.0;
    // new: DECISIONS 2026-11-25
    pub(super) const ROAD_PAINT_EDGE_M: f32 = 2.0;
    // new: DECISIONS 2026-11-25
    pub(super) const RIVERBANK_DARKEN: f32 = 0.62;
    // new: DECISIONS 2026-11-25
    pub(super) const RIVERBANK_BLEND: f32 = 0.85;
    // new: DECISIONS 2026-11-25
    pub(super) const RIVERBANK_DAMP_POWER: f32 = 0.75;
    // new: DECISIONS 2026-11-25
    pub(super) const PATCH_BROAD_WEIGHT: f32 = 0.65;
    // new: DECISIONS 2026-11-25
    pub(super) const PATCH_FINE_WEIGHT: f32 = 0.35;
    // new: DECISIONS 2026-11-25
    pub(super) const PATCH_BRIGHTNESS: f32 = 0.08;
    // new: DECISIONS 2026-11-25
    pub(super) const DESERT_DRY_START: f32 = 0.15;
    // new: DECISIONS 2026-11-25
    pub(super) const DESERT_DRY_FULL: f32 = 0.65;
    // new: DECISIONS 2026-11-25
    pub(super) const DESERT_DRY_STRENGTH: f32 = 0.35;
    // new: DECISIONS 2026-11-25
    pub(super) const DESERT_DRY_COLOR: Color = Color::new(242.0 / 255.0, 222.0 / 255.0, 178.0 / 255.0, 1.0);
    // new: DECISIONS 2026-11-25
    pub(super) const SNOW_HOLLOW_DEPTH_M: f32 = 2.0;
    // new: DECISIONS 2026-11-25
    pub(super) const SNOW_HOLLOW_STRENGTH: f32 = 0.55;

    pub fn new(seed: i32) -> Self {
        Self {
            paint: GroundPaint::new(seed),
            // godot: World/WorldGenerator.cs:67
            hue: GodotNoise::simplex(seed + 3, 0.012),
            // new: DECISIONS 2026-11-25
            patch_broad: GodotNoise::simplex(seed + 17, 0.007),
            // new: DECISIONS 2026-11-25
            patch_fine: GodotNoise::simplex(seed + 31, 0.042),
        }
    }

    pub fn build_triangles(
        &self,
        ctx: &ChunkPaintContext<'_>,
        biome_at: &dyn Fn(f32, f32) -> BiomeSample,
    ) -> Vec<GroundTriangle> {
        let cells = WorldGenerator::CELLS;
        let n = WorldGenerator::SAMPLES;
        let mut triangles = Vec::with_capacity(cells * cells * 2);
        for j in 0..cells {
            for i in 0..cells {
                let a = j * n + i;
                let (b, c, d) = (a + 1, a + n, a + n + 1);
                triangles.push(self.emit_triangle(ctx, i as i32, j as i32, 0, [a, b, c], biome_at));
                triangles.push(self.emit_triangle(ctx, i as i32, j as i32, 1, [b, d, c], biome_at));
            }
        }
        triangles
    }

    fn emit_triangle(
        &self,
        ctx: &ChunkPaintContext<'_>,
        cell_x: i32,
        cell_z: i32,
        half: i32,
        corners: [usize; 3],
        biome_at: &dyn Fn(f32, f32) -> BiomeSample,
    ) -> GroundTriangle {
        let mut p = [Vec3::ZERO; 3];
        for (k, &idx) in corners.iter().enumerate() {
            p[k] = Vec3::new(
                (idx % WorldGenerator::SAMPLES) as f32 * WorldGenerator::CELL,
                ctx.heights[idx],
                (idx / WorldGenerator::SAMPLES) as f32 * WorldGenerator::CELL,
            );
        }
        let normal = (p[2] - p[0]).cross(p[1] - p[0]).normalize();
        let forest = (ctx.forests[corners[0]] + ctx.forests[corners[1]] + ctx.forests[corners[2]]) / 3.0;
        let wx = ctx.coord.x as f32 * WorldGenerator::CHUNK_SIZE + (p[0].x + p[1].x + p[2].x) / 3.0;
        let wz = ctx.coord.y as f32 * WorldGenerator::CHUNK_SIZE + (p[0].z + p[1].z + p[2].z) / 3.0;
        let tri_y = (p[0].y + p[1].y + p[2].y) / 3.0;

        let camp_distance = SettlementGround::nearest_box_distance(ctx.settlements, wx, wz);
        let mut core_color = self.paint.paint(
            WorldGenerator::PLAINS_GRASS.lerp(WorldGenerator::FOREST_GRASS, forest),
            wx,
            wz,
            forest,
            normal.y,
            camp_distance,
        );
        if let (Some(city), Some(cg)) = (ctx.city, ctx.city_ground) {
            core_color = cg.paint(core_color, wx, wz, city, ctx.settlements, ctx.config);
        }
        if let Some(lake) = ctx.lake {
            core_color = lake.paint(core_color, wx, wz);
        }

        let hue_n = self.hue.get_noise_2d(wx, wz);
        let sample = biome_at(wx, wz);
        let mut color = if sample.outer <= 0.0 {
            core_color
        } else {
            let patch_n = (Self::PATCH_BROAD_WEIGHT * self.patch_broad.get_noise_2d(wx, wz)
                + Self::PATCH_FINE_WEIGHT * self.patch_fine.get_noise_2d(wx, wz))
            .clamp(-1.0, 1.0);
            let mut biome_color =
                self.biome_colour(&sample, tri_y, normal, hue_n, patch_n, ctx.registry);
            biome_color = Self::paint_outer_features(ctx, wx, wz, biome_color);
            core_color.lerp(biome_color, sample.outer)
        };
        if let Some(mine) = ctx.mine.filter(|m| m.pad_border_contains(wx, wz)) {
            color = self.pad_colour(&mine.cfg, wx, wz);
        }
        if let Some(metro) = ctx.metro {
            color = metro.paint_ground(color, wx, wz);
        }

        color *= 1.0 + Self::BRIGHTNESS_JITTER * Self::jitter(ctx.coord, cell_x, cell_z, half);
        color = Self::apply_hue(color, hue_n);
        GroundTriangle { positions: p, normal, color }
    }

    /// Packed dirt of the mine pad, with a little noise (data/mine.json colors.padRgb).
    fn pad_colour(&self, cfg: &crate::mine::MineConfig, wx: f32, wz: f32) -> Color {
        // new: DECISIONS 2026-12-08 (mine pad: 8-bit colour to 0..1)
        let [r, g, b] = cfg.colors.pad_rgb.map(|c| c as f32 / 255.0);
        let k = 1.0 + cfg.colors.pad_noise * self.patch_fine.get_noise_2d(wx, wz);
        Color::new((r * k).clamp(0.0, 1.0), (g * k).clamp(0.0, 1.0), (b * k).clamp(0.0, 1.0), 1.0)
    }

    fn apply_hue(color: Color, n: f32) -> Color {
        let r = (color.r * (1.0 + Self::HUE_SHIFT * n)).clamp(0.0, 1.0);
        let b = (color.b * (1.0 - Self::HUE_SHIFT * n)).clamp(0.0, 1.0);
        Color { r, g: color.g, b, a: color.a }
    }

    fn jitter(coord: IVec2, cell_x: i32, cell_z: i32, half: i32) -> f32 {
        // godot: World/WorldGenerator.cs:114
        let gx = coord.x * (WorldGenerator::CELLS as i32) + cell_x;
        let gz = coord.y * (WorldGenerator::CELLS as i32) + cell_z;
        let mut h = (gx as u32).wrapping_mul(73856093) // new: DECISIONS 2026-11-25
            ^ (gz as u32).wrapping_mul(19349663)
            ^ (half as u32).wrapping_mul(83492791); // new: DECISIONS 2026-11-25
        h ^= h >> 13; // new: DECISIONS 2026-11-25
        h = h.wrapping_mul(0x5bd1e995); // new: DECISIONS 2026-11-25
        h ^= h >> 15; // new: DECISIONS 2026-11-25
        ((h & 0xFFFF) as f32) / 32767.5 - 1.0 // new: DECISIONS 2026-11-25
    }
}
