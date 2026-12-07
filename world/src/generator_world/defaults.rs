//! Fallback data and the town sampling ring used while building a world.

use std::f32::consts::TAU;

use glam::Vec2;

use crate::rivers::RiversData;
use crate::roads::RoadsData;

// new: DECISIONS 2026-11-25
pub(super) const TOWN_MAX_RELIEF_M: f32 = 6.0;
// new: DECISIONS 2026-11-25
const TOWN_SAMPLE_RINGS: usize = 8;

pub(super) fn town_sample_points(center: Vec2, radius: f32) -> Vec<Vec2> {
    let mut pts = Vec::with_capacity(1 + TOWN_SAMPLE_RINGS * 2);
    pts.push(center);
    for ring in [0.5_f32, 1.0_f32] {
        let r = radius * ring;
        for i in 0..TOWN_SAMPLE_RINGS {
            let a = (i as f32) * TAU / (TOWN_SAMPLE_RINGS as f32);
            pts.push(center + Vec2::new(a.cos() * r, a.sin() * r));
        }
    }
    pts
}

pub(super) fn default_roads_data() -> RoadsData {
    RoadsData {
        trailhead_margin: 30.0,     // data: roads.json trailhead_margin
        trail_width: 4.0,           // data: roads.json trail_width
        highway_width: 8.0,         // data: roads.json highway_width
        point_spacing: 20.0,        // data: roads.json point_spacing
        wiggle_m: 40.0,             // data: roads.json wiggle_m
        wiggle_frequency: 0.0012,   // data: roads.json wiggle_frequency
        ring_radius_from_towns: 1.0, // data: roads.json ring_radius_from_towns
    }
}

pub(super) fn default_rivers_data() -> RiversData {
    RiversData {
        step_m: 25.0,               // data: rivers.json step_m
        max_length_m: 9000.0,       // data: rivers.json max_length_m
        core_margin_m: 150.0,       // data: rivers.json core_margin_m
        sample_count: 5,            // data: rivers.json sample_count
        sample_spread_deg: 50.0,    // data: rivers.json sample_spread_deg
        wiggle_deg: 6.0,            // data: rivers.json wiggle_deg
        wiggle_frequency: 0.0025,   // data: rivers.json wiggle_frequency
        target_pull: 0.6,           // data: rivers.json target_pull
        max_turn_deg: 12.0,         // data: rivers.json max_turn_deg
        width_start_m: 6.0,         // data: rivers.json width_start_m
        width_end_m: 16.0,          // data: rivers.json width_end_m
        depth_m: 1.6,               // data: rivers.json depth_m
        bed_depth_factor: 0.5,      // data: rivers.json bed_depth_factor
        bank_m: 6.0,                // data: rivers.json bank_m
        mesh_bank_overlap_m: 1.0,   // data: rivers.json mesh_bank_overlap_m
        grid_cell_m: 64.0,          // data: rivers.json grid_cell_m
        bridge_spans_m: vec![12.0, 16.0], // data: rivers.json bridge_spans_m
        crossing_merge_dist_m: 8.0, // data: rivers.json crossing_merge_dist_m
        rivers: Vec::new(),
    }
}
