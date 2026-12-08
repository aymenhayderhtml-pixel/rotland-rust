//! The smoothed rail bed height field sampled by terrain height.

use glam::Vec2;

use crate::math::smooth_step;

use super::data::RailData;
use super::line::RailLine;

/// The graded bed under the track: a smoothed height along the line, blended to the terrain at the edges.
#[derive(Debug, Clone, Default)]
pub struct RailHeightField {
    points: Vec<Vec2>,
    heights: Vec<f32>,
    line: Option<RailLine>,
    half_width: f32,
    edge: f32,
}

impl RailHeightField {
    /// No track: sampling always returns None.
    pub fn empty() -> Self {
        Self::default()
    }

    /// Builds the bed heights from the terrain under the line.
    pub fn build(line: &RailLine, data: &RailData, base_height: &dyn Fn(f32, f32) -> f32) -> Self {
        if line.is_empty() {
            return Self::empty();
        }
        let points = line.points().to_vec();
        let mut arc = Vec::with_capacity(points.len());
        arc.push(0.0_f32);
        for pair in points.windows(2) {
            let prev = *arc.last().unwrap_or(&0.0);
            arc.push(prev + pair[0].distance(pair[1]));
        }
        let total = arc.last().copied().unwrap_or(0.0) + points.last().copied().unwrap_or(Vec2::ZERO).distance(points[0]);
        let raw: Vec<f32> = points.iter().map(|p| base_height(p.x, p.y)).collect();
        let mut heights = Vec::with_capacity(points.len());
        for i in 0..points.len() {
            let (mut sum, mut count) = (0.0_f32, 0usize);
            for (j, h) in raw.iter().enumerate() {
                let d = (arc[j] - arc[i]).abs();
                let d = d.min(total - d);
                if d <= data.smooth_window_m {
                    sum += h;
                    count += 1;
                }
            }
            let smoothed = sum / (count.max(1) as f32);
            let offset = (smoothed - raw[i]).clamp(-data.max_bed_offset_m, data.max_bed_offset_m);
            heights.push(raw[i] + offset);
        }
        Self {
            points,
            heights,
            line: Some(line.clone()),
            half_width: data.track_half_width_m,
            edge: data.track_flatten_edge_m,
        }
    }

    /// The bed height and blend weight at `(x, z)`, or None away from the track.
    pub fn sample(&self, x: f32, z: f32) -> Option<(f32, f32)> {
        let line = self.line.as_ref()?;
        let p = Vec2::new(x, z);
        let mut best: Option<(f32, f32)> = None;
        for &i in line.segments_in_chunk(super::line::chunk_of(p)) {
            let (a, b) = line.segment(i);
            let ab = b - a;
            let len_sq = ab.length_squared();
            let t = if len_sq > 1e-6 {
                ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d = p.distance(a + ab * t);
            let max_d = self.half_width + self.edge;
            if d < max_d && best.is_none_or(|(_, bd)| d < bd) {
                let j = (i + 1) % self.points.len();
                let h = self.heights[i] + (self.heights[j] - self.heights[i]) * t;
                let weight = if d <= self.half_width {
                    1.0
                } else {
                    1.0 - smooth_step(self.half_width, max_d, d)
                };
                best = Some((h, weight));
            }
        }
        best
    }

    /// The bed height alone at `(x, z)`.
    pub fn height_at(&self, x: f32, z: f32) -> Option<f32> {
        self.sample(x, z).map(|(h, _)| h)
    }
}
