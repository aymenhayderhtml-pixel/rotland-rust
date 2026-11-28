//! R46b tunnel lines on the big map: one thin dashed line per tunnel, between its two station
//! centres. The segment and clip maths are pure; `draw_map.rs` calls `draw_tunnel_lines`.

use engine::egui::{self, Pos2, Rect, Stroke, pos2};
use glam::Vec2;
use world::metro::MetroLayout;
use world::metro::subway::{SubwayStation, subway_stations};
use world::metro::tunnel::{SubwayTunnel, subway_tunnels};

use super::draw_map::MetroMapConfig;

/// Dash length, gap length and width of a tunnel line, in screen pixels. // new: DECISIONS 2026-11-28 (R46b-01 map dash)
const DASH_PX: f32 = 6.0;
/// See `DASH_PX`. // new: DECISIONS 2026-11-28 (R46b-01 map dash)
const GAP_PX: f32 = 4.0;
/// See `DASH_PX`. // new: DECISIONS 2026-11-28 (R46b-01 map dash)
const WIDTH_PX: f32 = 1.5;

/// The tunnel lines of the map, as world XZ segments (one per tunnel).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct R46bMapLines {
    pub segments: Vec<(Vec2, Vec2)>,
}

impl R46bMapLines {
    /// The lines of the New Halden subway tunnels, from the station layout.
    pub fn from_layout(layout: &MetroLayout) -> Self {
        let stations = subway_stations(layout);
        let tunnels = subway_tunnels(&stations);
        Self { segments: r46b_tunnel_segments(&stations, &tunnels) }
    }
}

/// One segment per tunnel, from the centre of its `from` station to the centre of its `to`
/// station (world XZ). A tunnel whose station is missing is skipped.
pub fn r46b_tunnel_segments(stations: &[SubwayStation], tunnels: &[SubwayTunnel]) -> Vec<(Vec2, Vec2)> {
    let centre = |id: &str| stations.iter().find(|s| s.id == id).map(|s| s.centre);
    tunnels
        .iter()
        .filter_map(|t| Some((centre(&t.from)?, centre(&t.to)?)))
        .collect()
}

/// Liang-Barsky clip of the segment `a`-`b` to the box `[min, max]`. None when no part of it is
/// inside the box.
pub fn clip_segment(a: Vec2, b: Vec2, min: Vec2, max: Vec2) -> Option<(Vec2, Vec2)> {
    let d = b - a;
    let (mut t0, mut t1) = (0.0_f32, 1.0_f32);
    // (p, q) per box edge: the segment is inside while p * t <= q.
    let edges = [(-d.x, a.x - min.x), (d.x, max.x - a.x), (-d.y, a.y - min.y), (d.y, max.y - a.y)];
    for (p, q) in edges {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
            continue;
        }
        let r = q / p;
        if p < 0.0 {
            if r > t1 {
                return None;
            }
            t0 = t0.max(r);
        } else {
            if r < t0 {
                return None;
            }
            t1 = t1.min(r);
        }
    }
    Some((a + d * t0, a + d * t1))
}

/// Draws the tunnel lines. `to_screen` maps world XZ to screen points; each line is clipped to the
/// map `rect` first, so a tunnel that leaves the frame is cut at its edge.
pub fn draw_tunnel_lines(
    painter: &egui::Painter,
    lines: &R46bMapLines,
    to_screen: &impl Fn(Vec2) -> Pos2,
    rect: Rect,
    cfg: &MetroMapConfig,
) {
    let min = Vec2::new(rect.min.x, rect.min.y);
    let max = Vec2::new(rect.max.x, rect.max.y);
    let stroke = Stroke::new(WIDTH_PX, cfg.outline_color);
    for &(a, b) in &lines.segments {
        let (pa, pb) = (to_screen(a), to_screen(b));
        let Some((ca, cb)) = clip_segment(Vec2::new(pa.x, pa.y), Vec2::new(pb.x, pb.y), min, max) else {
            continue;
        };
        let path = [pos2(ca.x, ca.y), pos2(cb.x, cb.y)];
        painter.extend(egui::Shape::dashed_line(&path, stroke, DASH_PX, GAP_PX));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MIN: Vec2 = Vec2::new(0.0, 0.0);
    const MAX: Vec2 = Vec2::new(100.0, 100.0);

    #[test]
    fn a_segment_inside_the_frame_is_kept_whole() {
        let (a, b) = (Vec2::new(10.0, 10.0), Vec2::new(90.0, 40.0));
        assert_eq!(clip_segment(a, b, MIN, MAX), Some((a, b)));
    }

    #[test]
    fn a_segment_leaving_the_frame_is_cut_at_the_edge() {
        // From inside (50, 50) to far right (250, 50): cut at x = 100.
        let got = clip_segment(Vec2::new(50.0, 50.0), Vec2::new(250.0, 50.0), MIN, MAX);
        assert_eq!(got, Some((Vec2::new(50.0, 50.0), Vec2::new(100.0, 50.0))));
    }

    #[test]
    fn a_segment_crossing_the_frame_is_cut_at_both_edges() {
        // Left of the frame to right of it, at y = 20: kept between x = 0 and x = 100.
        let got = clip_segment(Vec2::new(-50.0, 20.0), Vec2::new(150.0, 20.0), MIN, MAX);
        assert_eq!(got, Some((Vec2::new(0.0, 20.0), Vec2::new(100.0, 20.0))));
    }

    #[test]
    fn a_segment_outside_the_frame_is_dropped() {
        assert_eq!(clip_segment(Vec2::new(-50.0, -10.0), Vec2::new(-5.0, 300.0), MIN, MAX), None);
        assert_eq!(clip_segment(Vec2::new(120.0, 0.0), Vec2::new(300.0, 90.0), MIN, MAX), None);
    }

    #[test]
    fn a_segment_above_the_frame_is_dropped() {
        // Runs at y = 110, above the frame's top edge at y = 100.
        assert_eq!(clip_segment(Vec2::new(-10.0, 110.0), Vec2::new(110.0, 110.0), MIN, MAX), None);
    }
}
