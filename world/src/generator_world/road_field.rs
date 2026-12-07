//! The smoothed road height field sampled by terrain height and bridge props.

use std::collections::HashMap;

use glam::Vec2;

use crate::math::{lerp, smooth_step};
use crate::roads::{RoadKind, RoadNetwork};

// new: DECISIONS 2026-11-25
const ROAD_SMOOTH_WINDOW_M: f32 = 40.0;
// new: DECISIONS 2026-11-25
const ROAD_FLATTEN_EDGE_M: f32 = 8.0;
// data: roads.json highway_width
const HIGHWAY_HALF_WIDTH_M: f32 = 4.0;
// data: roads.json trail_width
const TRAIL_HALF_WIDTH_M: f32 = 2.0;
// new: DECISIONS 2026-11-25
const ROAD_GRID_CELL_M: f32 = 64.0;

#[derive(Debug, Clone)]
pub(crate) struct RoadHeightField {
    roads: Vec<(RoadKind, Vec<Vec2>, Vec<f32>)>,
    cells: HashMap<(i32, i32), Vec<(usize, usize)>>,
}

impl RoadHeightField {
    pub(crate) fn empty() -> Self {
        Self {
            roads: Vec::new(),
            cells: HashMap::new(),
        }
    }

    pub(crate) fn build(network: &RoadNetwork, base_height: &dyn Fn(f32, f32) -> f32) -> Self {
        let mut roads = Vec::with_capacity(network.roads().len());
        let mut cells: HashMap<(i32, i32), Vec<(usize, usize)>> = HashMap::new();
        let pad = HIGHWAY_HALF_WIDTH_M + ROAD_FLATTEN_EDGE_M;

        for (road_idx, road) in network.roads().iter().enumerate() {
            let pts = &road.points;
            let mut arc = vec![0.0_f32; pts.len()];
            for i in 1..pts.len() {
                arc[i] = arc[i - 1] + pts[i - 1].distance(pts[i]);
            }
            let raw_h: Vec<f32> = pts.iter().map(|p| base_height(p.x, p.y)).collect();
            let mut smoothed = Vec::with_capacity(pts.len());
            for i in 0..pts.len() {
                let (mut sum, mut count) = (0.0_f32, 0usize);
                for j in 0..pts.len() {
                    if (arc[j] - arc[i]).abs() <= ROAD_SMOOTH_WINDOW_M {
                        sum += raw_h[j];
                        count += 1;
                    }
                }
                smoothed.push(sum / (count.max(1) as f32));
            }

            for seg_idx in 0..pts.len().saturating_sub(1) {
                let (a, b) = (pts[seg_idx], pts[seg_idx + 1]);
                let cx0 = ((a.x.min(b.x) - pad) / ROAD_GRID_CELL_M).floor() as i32;
                let cx1 = ((a.x.max(b.x) + pad) / ROAD_GRID_CELL_M).floor() as i32;
                let cz0 = ((a.y.min(b.y) - pad) / ROAD_GRID_CELL_M).floor() as i32;
                let cz1 = ((a.y.max(b.y) + pad) / ROAD_GRID_CELL_M).floor() as i32;
                for cz in cz0..=cz1 {
                    for cx in cx0..=cx1 {
                        cells.entry((cx, cz)).or_default().push((road_idx, seg_idx));
                    }
                }
            }
            roads.push((road.kind, pts.clone(), smoothed));
        }

        Self { roads, cells }
    }

    pub(crate) fn sample(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let key = (
            (x / ROAD_GRID_CELL_M).floor() as i32,
            (z / ROAD_GRID_CELL_M).floor() as i32,
        );
        let candidates = self.cells.get(&key)?;
        let p = Vec2::new(x, z);
        let mut best: Option<(f32, f32, f32)> = None;

        for &(road_idx, seg_idx) in candidates {
            let (kind, ref pts, ref heights) = self.roads[road_idx];
            let (a, b) = (pts[seg_idx], pts[seg_idx + 1]);
            let ab = b - a;
            let len_sq = ab.length_squared();
            let t = if len_sq > 1e-6 {
                ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = p.distance(a + ab * t);
            let half_w = match kind {
                RoadKind::Highway => HIGHWAY_HALF_WIDTH_M,
                RoadKind::Trail => TRAIL_HALF_WIDTH_M,
            };
            let max_d = half_w + ROAD_FLATTEN_EDGE_M;
            if d < max_d && best.is_none_or(|(_, _, bd)| d < bd) {
                let road_h = lerp(heights[seg_idx], heights[seg_idx + 1], t);
                let weight = if d <= half_w {
                    1.0
                } else {
                    1.0 - smooth_step(half_w, max_d, d)
                };
                best = Some((road_h, weight, d));
            }
        }
        best.map(|(h, w, _)| (h, w))
    }

    pub(crate) fn road_height_at(&self, x: f32, z: f32) -> Option<f32> {
        self.sample(x, z).map(|(h, _)| h)
    }
}
