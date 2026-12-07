//! Outer-world feature painting: town streets, river banks and roads.

use glam::Vec2;

use crate::color::Color;
use crate::math::smooth_step;
use crate::roads::RoadKind;
use crate::towns::BOARDWALK_MODEL;

use super::{ChunkPaintContext, TerrainPaint};

impl TerrainPaint {
    pub(super) fn paint_outer_features(
        ctx: &ChunkPaintContext<'_>,
        wx: f32,
        wz: f32,
        mut color: Color,
    ) -> Color {
        let p = Vec2::new(wx, wz);
        if let Some(town) = ctx.towns.iter().find(|t| t.contains_point(p)) {
            if town
                .lots
                .iter()
                .any(|lot| lot.building != BOARDWALK_MODEL && lot.contains_point(p))
            {
                color = Self::PACKED_DIRT;
            }
            let right = Vec2::new(-town.street_dir.y, town.street_dir.x);
            let street_dist = (p - town.center).dot(right).abs();
            if street_dist < Self::HIGHWAY_HALF_WIDTH_M + Self::ROAD_PAINT_EDGE_M {
                let t = if street_dist <= Self::HIGHWAY_HALF_WIDTH_M {
                    0.0
                } else {
                    smooth_step(
                        Self::HIGHWAY_HALF_WIDTH_M,
                        Self::HIGHWAY_HALF_WIDTH_M + Self::ROAD_PAINT_EDGE_M,
                        street_dist,
                    )
                };
                color = Self::ASPHALT.lerp(color, t);
            }
        }

        if let Some(rivers) = ctx.rivers
            && let Some((_, blend)) = rivers.carve(wx, wz)
        {
            let damp = blend.powf(Self::RIVERBANK_DAMP_POWER);
            let wet_bank = Color::new(
                color.r * Self::RIVERBANK_DARKEN,
                color.g * Self::RIVERBANK_DARKEN,
                color.b * Self::RIVERBANK_DARKEN,
                1.0,
            );
            color = color.lerp(wet_bank, damp * Self::RIVERBANK_BLEND);
        }

        let in_water = ctx.rivers.is_some_and(|r| r.water_at(wx, wz).is_some());
        if !in_water
            && let Some(roads) = ctx.roads
            && let Some((dist, kind)) = roads.distance_to_road(p)
        {
            let half_w = match kind {
                RoadKind::Highway => Self::HIGHWAY_HALF_WIDTH_M,
                RoadKind::Trail => Self::TRAIL_HALF_WIDTH_M,
            };
            if dist < half_w + Self::ROAD_PAINT_EDGE_M {
                let road_col = match kind {
                    RoadKind::Highway => Self::ASPHALT,
                    RoadKind::Trail => Self::PACKED_DIRT,
                };
                let t = if dist <= half_w {
                    0.0
                } else {
                    smooth_step(half_w, half_w + Self::ROAD_PAINT_EDGE_M, dist)
                };
                color = road_col.lerp(color, t);
            }
        }
        color
    }
}
