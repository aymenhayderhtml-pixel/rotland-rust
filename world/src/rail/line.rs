//! The rail polyline: stations, arc length, position along the track and a chunk index.

use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

use glam::{IVec2, Vec2};

use crate::math::{lerp, yaw_facing};
use crate::towns::TownSite;

use super::data::RailData;

/// Chunk cell size (the same 64 m as `WorldGenerator::CHUNK_SIZE`).
// new: DECISIONS 2026-12-07 (rail chunk index matches the generator's 64 m chunks)
pub const CELL_M: f32 = 64.0;

/// A station on the line, with its place and distance from the loop start.
#[derive(Debug, Clone, PartialEq)]
pub struct RailStation {
    pub town: String,
    pub name: String,
    pub pos: Vec2,
    /// Unit direction from the track toward the town (the platform side).
    pub inward: Vec2,
    pub yaw: f32,
    pub s: f32,
}

/// A point on the track: position, unit tangent and the Godot yaw facing along it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrackPoint {
    pub pos: Vec2,
    pub tangent: Vec2,
    pub yaw: f32,
}

/// The closed rail loop through the outer towns.
#[derive(Debug, Clone, Default)]
pub struct RailLine {
    points: Vec<Vec2>,
    cumulative: Vec<f32>,
    length: f32,
    stations: Vec<RailStation>,
    cells: HashMap<(i32, i32), Vec<usize>>,
}

impl RailLine {
    /// No track (before the outer world is attached, and in unit tests).
    pub fn empty() -> Self {
        Self::default()
    }

    /// Builds the loop through the station anchors of `data.route`.
    pub fn build(data: &RailData, towns: &[TownSite], origin: Vec2) -> Self {
        let mut anchors = Vec::new();
        let mut names = Vec::new();
        for town_key in &data.route {
            let Some(town) = towns.iter().find(|t| &t.key == town_key) else {
                continue;
            };
            let outward = (town.center - origin).normalize_or_zero();
            let outward = if outward.length_squared() > 0.0 { outward } else { Vec2::X };
            anchors.push(town.center + outward * (town.radius + data.station_margin_m));
            names.push((
                town.key.clone(),
                data.station(town_key).map_or_else(|| town.name.clone(), |s| s.name.clone()),
            ));
        }
        if anchors.len() < 2 {
            return Self::empty();
        }

        let angles: Vec<f32> = anchors
            .iter()
            .map(|p| (*p - origin).y.atan2((*p - origin).x))
            .collect();
        let radii: Vec<f32> = anchors.iter().map(|p| p.distance(origin)).collect();

        let mut points = vec![anchors[0]];
        let mut station_at = vec![0usize];
        let n = anchors.len();
        for i in 0..n {
            let j = (i + 1) % n;
            let a = anchors[i];
            let b = anchors[j];
            // Shortest turn from a to b, so the loop follows the towns in running order
            // even when that order runs clockwise around the camp.
            let delta = (angles[j] - angles[i] + PI).rem_euclid(TAU) - PI;
            let chord = a.distance(b);
            let steps = ((chord.max(data.point_spacing_m)) / data.point_spacing_m)
                .ceil()
                .max(1.0) as usize;
            for k in 1..steps {
                let t = k as f32 / steps as f32;
                let angle = angles[i] + delta * t;
                let r = lerp(radii[i], radii[j], t);
                points.push(origin + Vec2::new(angle.cos(), angle.sin()) * r);
            }
            if j != 0 {
                points.push(b);
                station_at.push(points.len() - 1);
            }
        }

        let mut cumulative = Vec::with_capacity(points.len());
        cumulative.push(0.0);
        for pair in points.windows(2) {
            let prev = *cumulative.last().unwrap_or(&0.0);
            cumulative.push(prev + pair[0].distance(pair[1]));
        }
        let length = cumulative.last().copied().unwrap_or(0.0) + points.last().copied().unwrap_or(Vec2::ZERO).distance(points[0]);

        let mut line = Self {
            points,
            cumulative,
            length,
            stations: Vec::new(),
            cells: HashMap::new(),
        };
        line.stations = station_at
            .iter()
            .enumerate()
            .map(|(i, &idx)| {
                let s = line.cumulative[idx];
                let tp = line.point_at(s);
                let town_center = towns.iter().find(|t| t.key == names[i].0).map_or(tp.pos, |t| t.center);
                RailStation {
                    town: names[i].0.clone(),
                    name: names[i].1.clone(),
                    pos: tp.pos,
                    inward: (town_center - tp.pos).normalize_or_zero(),
                    yaw: tp.yaw,
                    s,
                }
            })
            .collect();
        line.build_cells(data.track_half_width_m + data.track_flatten_edge_m);
        line
    }

    /// Registers each segment in every 64 m cell its padded bounds touch.
    fn build_cells(&mut self, pad: f32) {
        self.cells.clear();
        for i in 0..self.points.len() {
            let (a, b) = self.segment(i);
            let x0 = ((a.x.min(b.x) - pad) / CELL_M).floor() as i32;
            let x1 = ((a.x.max(b.x) + pad) / CELL_M).floor() as i32;
            let z0 = ((a.y.min(b.y) - pad) / CELL_M).floor() as i32;
            let z1 = ((a.y.max(b.y) + pad) / CELL_M).floor() as i32;
            for z in z0..=z1 {
                for x in x0..=x1 {
                    self.cells.entry((x, z)).or_default().push(i);
                }
            }
        }
    }

    /// The stations in route order.
    pub fn stations(&self) -> &[RailStation] {
        &self.stations
    }

    /// Polyline points (the last point does not repeat the first).
    pub fn points(&self) -> &[Vec2] {
        &self.points
    }

    /// Total loop length in metres.
    pub fn length(&self) -> f32 {
        self.length
    }

    /// True when no track was built.
    pub fn is_empty(&self) -> bool {
        self.points.len() < 2
    }

    /// Segment `i` (the last one closes the loop).
    pub fn segment(&self, i: usize) -> (Vec2, Vec2) {
        let a = self.points[i];
        let b = self.points.get(i + 1).copied().unwrap_or(self.points[0]);
        (a, b)
    }

    /// Segment length, closing the loop on the last segment.
    pub fn segment_len(&self, i: usize) -> f32 {
        if i + 1 < self.cumulative.len() {
            self.cumulative[i + 1] - self.cumulative[i]
        } else {
            self.length - self.cumulative[i]
        }
    }

    /// Arc distance of polyline point `i` from the loop start.
    pub fn arc_at(&self, i: usize) -> f32 {
        self.cumulative.get(i).copied().unwrap_or(self.length)
    }

    /// The point `s` metres along the loop (wraps around).
    pub fn point_at(&self, s: f32) -> TrackPoint {
        if self.is_empty() || self.length <= f32::EPSILON {
            let pos = self.points.first().copied().unwrap_or(Vec2::ZERO);
            return TrackPoint { pos, tangent: Vec2::Y, yaw: yaw_facing(Vec2::Y) };
        }
        let s = s.rem_euclid(self.length);
        let idx = match self.cumulative.binary_search_by(|d| d.total_cmp(&s)) {
            Ok(i) => i.min(self.points.len().saturating_sub(1)),
            Err(i) => i.saturating_sub(1).min(self.points.len().saturating_sub(1)),
        };
        let (a, b) = self.segment(idx);
        let seg_len = self.segment_len(idx);
        let local = if seg_len > f32::EPSILON {
            ((s - self.cumulative[idx]) / seg_len).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let tangent = (b - a).normalize_or_zero();
        TrackPoint { pos: a.lerp(b, local), tangent, yaw: yaw_facing(tangent) }
    }

    /// The shortest horizontal distance from `p` to the track, or None when no track is near.
    pub fn distance_to_line(&self, p: Vec2) -> Option<f32> {
        let key = ((p.x / CELL_M).floor() as i32, (p.y / CELL_M).floor() as i32);
        let segments = self.cells.get(&key)?;
        let mut best = f32::MAX;
        for &i in segments {
            let (a, b) = self.segment(i);
            let ab = b - a;
            let len_sq = ab.length_squared();
            let t = if len_sq > 1e-6 {
                ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0)
            } else {
                0.0
            };
            best = best.min(p.distance(a + ab * t));
        }
        (best < f32::MAX).then_some(best)
    }

    /// Segments touching chunk `coord` (for prop placement).
    pub fn segments_in_chunk(&self, coord: IVec2) -> &[usize] {
        self.cells.get(&(coord.x, coord.y)).map_or(&[], Vec::as_slice)
    }

    /// The nearest station to `p` within `max_dist`, with its index and distance.
    pub fn station_near(&self, p: Vec2, max_dist: f32) -> Option<(usize, f32)> {
        self.stations
            .iter()
            .enumerate()
            .map(|(i, st)| (i, st.pos.distance(p)))
            .filter(|(_, d)| *d <= max_dist)
            .min_by(|a, b| a.1.total_cmp(&b.1))
    }

    /// Station index for a town key.
    pub fn station_index(&self, town: &str) -> Option<usize> {
        self.stations.iter().position(|s| s.town == town)
    }
}

/// The chunk a world point falls in.
pub fn chunk_of(p: Vec2) -> IVec2 {
    IVec2::new((p.x / CELL_M).floor() as i32, (p.y / CELL_M).floor() as i32)
}
