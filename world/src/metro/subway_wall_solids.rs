//! Solid walls of the subway stations, built from the same list as the visible wall panels (R48).
//! The visible tiles stand about 0.26 m inside the room. With the solid wall on the room's edge,
//! the camera stopped behind the tiles, and some visible walls had nothing solid at all.

use glam::{Vec2, Vec3};

use crate::metro::subway::SubwayStation;
use crate::metro::subway_props::{SEG_M, SEGMENT, WALL, station_pieces};

/// Height of the wall segment model. // new: DECISIONS 2026-11-29 (subway_wall_segment.glb)
pub const SEGMENT_HEIGHT_M: f32 = 3.5;
/// Half thickness of the wall segment model. // new: DECISIONS 2026-11-29 (subway_wall_segment.glb)
const SEGMENT_HALF_M: f32 = 0.167;
/// Half thickness of the tile panel model. // new: DECISIONS 2026-11-29 (subway_wall_tile_panel.glb)
const PANEL_HALF_M: f32 = 0.058;

/// One visible wall piece: the middle of its tile face at floor height, and the way into the room.
#[derive(Clone, Copy, Debug)]
pub struct WallFace {
    pub face: Vec3,
    pub inward: Vec2,
    /// Distance from the tile face back to the rear of the wall segment.
    pub depth_m: f32,
}

/// Every visible wall piece of one station. `open` marks the platform ends that open into a tunnel.
pub fn wall_faces(st: &SubwayStation, open: [bool; 2]) -> Vec<WallFace> {
    // `wall_run` always pushes a segment and then its tile panel.
    station_pieces(st, open)
        .windows(2)
        .filter(|w| w[0].0 == SEGMENT && w[1].0 == WALL)
        .map(|w| {
            let (segment, panel) = (w[0].1, w[1].1);
            let gap = Vec2::new(panel.x - segment.x, panel.z - segment.z);
            let inward = gap.normalize_or_zero();
            let out = inward * PANEL_HALF_M;
            WallFace {
                face: panel + Vec3::new(out.x, 0.0, out.y),
                inward,
                depth_m: gap.length() + PANEL_HALF_M + SEGMENT_HALF_M,
            }
        })
        .collect()
}

/// One solid box (8 world points) per visible wall piece, its front exactly on the tile face.
pub fn wall_colliders(st: &SubwayStation, open: [bool; 2]) -> Vec<Vec<[f32; 3]>> {
    wall_faces(st, open)
        .iter()
        .map(|w| {
            let face = Vec2::new(w.face.x, w.face.z);
            let along = w.inward.perp() * (SEG_M * 0.5);
            let back = -w.inward * w.depth_m;
            let mut pts = Vec::new();
            for c in [face - along, face + along, face + along + back, face - along + back] {
                pts.push([c.x, w.face.y, c.y]);
                pts.push([c.x, w.face.y + SEGMENT_HEIGHT_M, c.y]);
            }
            pts
        })
        .collect()
}
