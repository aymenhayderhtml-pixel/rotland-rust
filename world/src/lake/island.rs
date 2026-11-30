use glam::Vec2;

use crate::lake::config::IslandConfig;
use crate::math::smooth_step;

/// One island in the lake, as a pure shape and height rule.
///
/// `shore_distance` is positive on the island land and negative in the water
/// around it, like `LakeLayout::shore_distance`.
#[derive(Debug, Clone, PartialEq)]
pub struct Island {
    pub centre: Vec2,
    /// Radius of the island at the waterline.
    pub ground_radius: f32,
    /// Beach width, inland from the waterline.
    pub beach_width: f32,
    /// Shallow shelf width around the island.
    pub shelf_width: f32,
    /// Height of the flat top above the water level.
    pub rise: f32,
    /// Amplitude of the irregular outline.
    pub edge_noise: f32,
    /// Number of waves in the irregular outline.
    pub edge_waves: f32,
    /// Width over which sand fades to grass past the beach.
    pub paint_blend: f32,
}

/// Direction used when the lake has no dock: +Y, which gives the same spot as the old fixed offset.
// new: DECISIONS 2026-11-30 (fixed fallback when there is no dock to measure from)
const NO_DOCK_DIRECTION: Vec2 = Vec2::Y;

/// Island centre, placed relative to dock 0 so it stays off the boat routes in every layout.
/// `to_dock` points from the lake centre to dock 0's end; the island sits `islandSideM` to its
/// right and `islandAwayM` back towards the centre.
pub fn island_centre(lake_centre: Vec2, dock0_end: Option<Vec2>, cfg: &IslandConfig) -> Vec2 {
    let to_dock = dock0_end
        .map(|end| end - lake_centre)
        .filter(|v| v.length_squared() > 1e-6)
        .map(|v| v.normalize())
        .unwrap_or(NO_DOCK_DIRECTION);
    let side = Vec2::new(to_dock.y, -to_dock.x);
    lake_centre + side * cfg.island_side_m - to_dock * cfg.island_away_m
}

/// Builds the island from its config, placed relative to the lake centre and dock 0.
pub fn island_from_config(lake_centre: Vec2, dock0_end: Option<Vec2>, cfg: &IslandConfig) -> Island {
    Island {
        centre: island_centre(lake_centre, dock0_end, cfg),
        ground_radius: cfg.ground_radius_m,
        beach_width: cfg.beach_width_m,
        shelf_width: cfg.shelf_width_m,
        rise: cfg.rise_m,
        edge_noise: cfg.edge_noise_m,
        edge_waves: cfg.edge_noise_waves,
        paint_blend: cfg.paint_blend_m,
    }
}

/// Number of bisection steps used to find the waterline along a ray.
// new: DECISIONS 2026-11-30 (precision well under 1 cm for a 34 m island)
const BISECT_STEPS: u32 = 40;

/// Search range along a ray, as a multiple of the island radius.
// new: DECISIONS 2026-11-30 (always far enough to be outside the island)
const SEARCH_RANGE_FACTOR: f32 = 2.0;

impl Island {
    /// Signed distance to the island waterline (positive on land, 0 at the waterline).
    pub fn shore_distance(&self, p: Vec2) -> f32 {
        let d = p - self.centre;
        let angle = d.y.atan2(d.x);
        let wobble = self.edge_noise * (self.edge_waves * angle).sin();
        self.ground_radius - d.length() + wobble
    }

    /// Ground height on the island land and its beach. `None` in the water.
    pub fn ground_height(&self, p: Vec2, water_level: f32) -> Option<f32> {
        let d = self.shore_distance(p);
        if d < 0.0 {
            return None;
        }
        Some(water_level + self.rise * smooth_step(0.0, self.beach_width, d))
    }

    /// Depth of the island shelf below the water level. Zero on land and at the waterline.
    pub fn shelf_depth(&self, p: Vec2, max_depth: f32) -> f32 {
        let d = self.shore_distance(p);
        if d >= 0.0 {
            return 0.0;
        }
        smooth_step(0.0, self.shelf_width, -d) * max_depth
    }

    /// Unit direction from the island centre towards `toward` (+X if they coincide).
    fn direction(&self, toward: Vec2) -> Vec2 {
        let d = toward - self.centre;
        if d.length_squared() > 1e-6 {
            d.normalize()
        } else {
            Vec2::X
        }
    }

    /// The waterline point in the direction of `toward`, found by bisection from the centre.
    pub fn landing_spot(&self, toward: Vec2) -> Vec2 {
        let dir = self.direction(toward);
        let mut inside = 0.0_f32;
        let mut outside = self.ground_radius * SEARCH_RANGE_FACTOR;
        for _ in 0..BISECT_STEPS {
            let mid = 0.5 * (inside + outside);
            if self.shore_distance(self.centre + dir * mid) > 0.0 {
                inside = mid;
            } else {
                outside = mid;
            }
        }
        self.centre + dir * (0.5 * (inside + outside))
    }

    /// A point `metres` beyond the waterline in the direction of `toward`.
    /// Negative `metres` gives a point inland.
    pub fn point_out(&self, toward: Vec2, metres: f32) -> Vec2 {
        self.landing_spot(toward) + self.direction(toward) * metres
    }
}
