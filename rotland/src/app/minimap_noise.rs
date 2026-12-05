//! Minimap noise rings (R61-10): the pool that guns, the car and screams feed, and its draw.
//!
//! The pool and its limits live in `game_camp::map::noise_rings` (pure logic). This file loads
//! `data/noise_rings.json`, holds the pool in the actors state and draws the rings on the mini-map.
//! Colours come from the data file, not from Rust.

use std::f32::consts::TAU;

use engine::egui::{self, Color32, Pos2, Stroke, pos2};
use game::clip_segment_to_circle;
use game::map::{NoiseKind, NoiseRingConfig, NoiseRings};
use glam::{Vec2, Vec3};
use serde::Deserialize;

const DATA_FILE: &str = "data/noise_rings.json";
const RING_SEGMENTS: usize = 40; // new: DECISIONS 2026-12-05 (polyline steps per ring, drawing detail only)
const RING_STROKE_PX: f32 = 2.0; // new: DECISIONS 2026-12-05 (ring line width on the mini-map, R61-10 spec)

// new: DECISIONS 2026-12-05 (test-only layout for --noise-demo: 15-40 m out, one ring per kind)
const DEMO_RINGS: [(NoiseKind, Vec2, f32); 3] = [
    (NoiseKind::Gun, Vec2::new(25.0, 0.0), 30.0),
    (NoiseKind::Car, Vec2::new(0.0, -30.0), 40.0),
    (NoiseKind::Scream, Vec2::new(-18.0, 18.0), 25.0),
];

/// Ring colours (RGBA 0-255), one per kind, from `colors` in `data/noise_rings.json`.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct RingColors {
    pub gun: [u8; 4],
    pub car: [u8; 4],
    pub scream: [u8; 4],
}

#[derive(Deserialize)]
struct ColorsFile {
    colors: RingColors,
}

fn read_data_file() -> Result<String, String> {
    let path = paths::repo_path(DATA_FILE);
    std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))
}

/// Pool limits (`cap`, `lifetimeSeconds`) from `data/noise_rings.json`.
pub fn load_ring_config() -> Result<NoiseRingConfig, String> {
    NoiseRingConfig::from_json(&read_data_file()?)
}

/// Ring colours from `colors` in `data/noise_rings.json`.
pub fn load_ring_colors() -> Result<RingColors, String> {
    let file: ColorsFile = serde_json::from_str(&read_data_file()?)
        .map_err(|e| format!("noise_rings.json colors: {e}"))?;
    Ok(file.colors)
}

/// The mini-map's noise rings: the pool and the colours. Loaded once, when the actors state is made.
/// If the data file is broken the error is logged and no rings are shown (no crash).
#[derive(Debug)]
pub struct MinimapRings {
    pool: Option<NoiseRings>,
    colors: Option<RingColors>,
}

impl Default for MinimapRings {
    fn default() -> Self {
        let pool = match load_ring_config() {
            Ok(cfg) => Some(NoiseRings::new(cfg)),
            Err(e) => {
                log::error!("minimap noise rings off: {e}");
                None
            }
        };
        let colors = match load_ring_colors() {
            Ok(c) => Some(c),
            Err(e) => {
                log::error!("minimap noise ring colours off: {e}");
                None
            }
        };
        Self { pool, colors }
    }
}

impl MinimapRings {
    pub fn pool(&self) -> Option<&NoiseRings> {
        self.pool.as_ref()
    }

    /// Ages the rings. Called once per frame from the gun block (the only per-frame place that owns both `dt` and the actors).
    pub fn tick(&mut self, dt: f32) {
        if let Some(p) = self.pool.as_mut() {
            p.tick(dt);
        }
    }

    pub fn push(&mut self, kind: NoiseKind, xz: Vec2, radius: f32) {
        if let Some(p) = self.pool.as_mut() {
            p.push(kind, xz, radius);
        }
    }

    /// One gunshot: the ring uses the noise's x and z.
    pub fn push_gun(&mut self, position: Vec3, radius: f32) {
        let (xz, r) = gun_ring_from(position, radius);
        self.push(NoiseKind::Gun, xz, r);
    }

    /// Engine and horn events of the cars, as `(position, radius)` pairs.
    pub fn push_car_events(&mut self, events: &[(Vec3, f32)]) {
        for &(position, radius) in events {
            self.push(NoiseKind::Car, Vec2::new(position.x, position.z), radius);
        }
    }

    /// One zombie scream, with the zombie's scream radius.
    pub fn push_scream(&mut self, position: Vec3, radius: f32) {
        self.push(NoiseKind::Scream, Vec2::new(position.x, position.z), radius);
    }

    /// `--noise-demo`: one ring of each kind, placed around the player.
    pub fn push_demo(&mut self, player_xz: Vec2) {
        for (kind, offset, radius) in DEMO_RINGS {
            self.push(kind, player_xz + offset, radius);
        }
    }
}

/// The ring for one gunshot: its centre on the ground (x, z) and its radius.
pub fn gun_ring_from(noise_pos: Vec3, radius: f32) -> (Vec2, f32) {
    (Vec2::new(noise_pos.x, noise_pos.z), radius)
}

/// Where a world point (x, z) sits on the mini-map, relative to the mini-map centre (the player).
/// Same axis convention as the other mini-map markers (`game::world_to_minimap_offset`).
pub fn ring_screen_offset(ring_xz: Vec2, player_xz: Vec2, px_per_metre: f32) -> Vec2 {
    (ring_xz - player_xz) * px_per_metre
}

fn colour_of(colors: RingColors, kind: NoiseKind) -> [u8; 4] {
    match kind {
        NoiseKind::Gun => colors.gun,
        NoiseKind::Car => colors.car,
        NoiseKind::Scream => colors.scream,
    }
}

/// Draws every ring as a thin circle, fading with its age. Parts outside the disk are left out.
pub fn draw_noise_rings(
    painter: &egui::Painter,
    centre: Pos2,
    player_xz: Vec2,
    pool: &MinimapRings,
    px_per_metre: f32,
    disk_r: f32,
) {
    let (Some(rings), Some(colors)) = (pool.pool(), pool.colors) else {
        return;
    };
    for ring in rings.rings() {
        let base = colour_of(colors, ring.kind);
        let alpha = (f32::from(base[3]) * rings.fade(ring)).round() as u8;
        if alpha == 0 {
            continue;
        }
        let stroke = Stroke::new(
            RING_STROKE_PX,
            Color32::from_rgba_unmultiplied(base[0], base[1], base[2], alpha),
        );
        let offset = ring_screen_offset(ring.position, player_xz, px_per_metre);
        let r_px = ring.radius * px_per_metre;
        for (a, b) in ring_pieces_in_disk(offset, r_px, disk_r) {
            painter.line_segment(
                [pos2(centre.x + a.x, centre.y + a.y), pos2(centre.x + b.x, centre.y + b.y)],
                stroke,
            );
        }
    }
}

/// The ring as short straight pieces, cut exactly at the round mini-map edge (`disk_r`).
/// `offset` is the ring centre and `r_px` its radius, both in mini-map pixels from the centre.
/// Each piece lies inside the disk, so a ring that reaches past the edge ends on the round rim.
pub fn ring_pieces_in_disk(offset: Vec2, r_px: f32, disk_r: f32) -> Vec<(Vec2, Vec2)> {
    let points: Vec<Vec2> = (0..=RING_SEGMENTS)
        .map(|i| {
            let a = i as f32 / RING_SEGMENTS as f32 * TAU;
            offset + Vec2::new(a.cos(), a.sin()) * r_px
        })
        .collect();
    points
        .windows(2)
        .filter_map(|pair| clip_segment_to_circle(pair[0], pair[1], disk_r))
        .collect()
}

#[cfg(test)]
mod storage_fix_tests {
    use super::*;

    #[test]
    fn storage_fix_car_events_and_screams_add_rings() {
        let mut rings = MinimapRings::default();
        rings.push_car_events(&[(Vec3::new(1.0, 0.0, 2.0), 40.0)]);
        rings.push_scream(Vec3::new(3.0, 0.0, 4.0), 17.5);
        let list = rings.pool().expect("pool loads").rings();
        assert_eq!(list.len(), 2, "one car ring and one scream ring");
        assert_eq!(list[0].kind, NoiseKind::Car);
        assert_eq!(list[1].kind, NoiseKind::Scream);
        assert_eq!(list[1].position, Vec2::new(3.0, 4.0));
    }

    #[test]
    fn storage_look_noise_ring_inside_disk_is_whole() {
        let pieces = ring_pieces_in_disk(Vec2::ZERO, 30.0, 50.0);
        let length: f32 = pieces.iter().map(|(a, b)| a.distance(*b)).sum();
        assert!((length - TAU * 30.0).abs() < 0.5, "the whole ring is drawn, length {length}");
    }

    #[test]
    fn storage_look_noise_ring_past_the_edge_ends_on_the_rim() {
        // A ring of radius 30 centred 40 px from the middle: part of it is outside the 50 px disk
        let pieces = ring_pieces_in_disk(Vec2::new(0.0, 40.0), 30.0, 50.0);
        assert!(!pieces.is_empty(), "part of the ring is inside");
        for (a, b) in &pieces {
            assert!(a.length() <= 50.0 + 1e-3 && b.length() <= 50.0 + 1e-3, "every piece is inside the disk");
        }
        let on_rim = pieces.iter().filter(|(a, b)| (a.length() - 50.0).abs() < 1e-2 || (b.length() - 50.0).abs() < 1e-2).count();
        assert!(on_rim >= 2, "the cut ends sit exactly on the round rim, not on a straight edge");
    }

    #[test]
    fn storage_look_noise_ring_outside_disk_is_not_drawn() {
        assert!(ring_pieces_in_disk(Vec2::new(200.0, 0.0), 30.0, 50.0).is_empty());
    }
}
