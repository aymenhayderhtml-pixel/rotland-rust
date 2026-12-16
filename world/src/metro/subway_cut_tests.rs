//! Unit tests for `subway_cut.rs` (R46a shaft cut mask).

use glam::{IVec2, Vec2};

use crate::metro::config::MetroConfig;
use crate::metro::layout::MetroLayout;
use crate::metro::place::MetroSite;
use crate::metro::subway::{SubwayStation, TERRAIN_CELL_M, subway_stations};
use crate::metro::subway_cut::{CUT_CELLS, cut_cells};

const CHUNK_M: f32 = 64.0;

fn stations() -> Vec<SubwayStation> {
    let cfg = MetroConfig::load_from_file(paths::repo_path("data/metro.json")).unwrap();
    let site = MetroSite {
        key: cfg.key.clone(),
        name: cfg.name.clone(),
        center: Vec2::new(6000.0, 0.0),
        yaw: 0.3,
        half_size: cfg.size_blocks as f32 * cfg.block_size * 0.5,
        ground_y: 12.0,
    };
    subway_stations(&MetroLayout::generate(site, &cfg))
}

fn chunk_of(p: Vec2) -> IVec2 {
    IVec2::new((p.x / CHUNK_M).floor() as i32, (p.y / CHUNK_M).floor() as i32)
}

#[test]
fn chunk_with_no_shaft_returns_none() {
    let st = stations();
    assert!(cut_cells(&st, IVec2::new(100_000, 100_000)).is_none());
}

#[test]
fn cut_mask_covers_exactly_the_shaft_cells() {
    for station in &stations() {
        for shaft in &station.shafts {
            // Only this shaft: a station-shaped slice holding just it.
            let mut alone = station.clone();
            alone.shafts = vec![shaft.clone()];
            alone.room_cuts.clear();
            let alone = [alone];
            // Count the cut cells over every chunk the shaft's rectangle touches.
            let lo = chunk_of(shaft.cut_min);
            let hi = chunk_of(shaft.cut_max - Vec2::splat(1e-3));
            let mut cut = 0usize;
            for cz in lo.y..=hi.y {
                for cx in lo.x..=hi.x {
                    if let Some(mask) = cut_cells(&alone, IVec2::new(cx, cz)) {
                        cut += mask.iter().filter(|c| **c).count();
                    }
                }
            }
            let area = (shaft.cut_max.x - shaft.cut_min.x) * (shaft.cut_max.y - shaft.cut_min.y);
            let expected = (area / (TERRAIN_CELL_M * TERRAIN_CELL_M)).round() as usize;
            assert!(expected > 0);
            assert_eq!(cut, expected, "shaft of {} cuts {cut} cells, expected {expected}", station.id);
        }
    }
}

#[test]
fn mask_is_row_major_and_marks_the_cut_corner_cell() {
    let mut st = stations();
    st[0].room_cuts.clear(); // the rooms touch this corner: keep only the shaft
    let shaft = &st[0].shafts[0];
    let coord = chunk_of(shaft.cut_min);
    let mask = cut_cells(&st, coord).expect("a chunk with a shaft has a mask");
    assert_eq!(mask.len(), CUT_CELLS * CUT_CELLS);
    let origin = Vec2::new(coord.x as f32, coord.y as f32) * CHUNK_M;
    let i = ((shaft.cut_min.x - origin.x) / TERRAIN_CELL_M + 0.5).floor() as usize;
    let j = ((shaft.cut_min.y - origin.y) / TERRAIN_CELL_M + 0.5).floor() as usize;
    assert!(mask[j * CUT_CELLS + i], "the corner cell (i={i}, j={j}) must be cut");
    // The cell one column to the outside of the rectangle is not cut.
    if i > 0 {
        assert!(!mask[j * CUT_CELLS + i - 1]);
    }
}

#[test]
fn station_hall_is_a_room_cut_and_far_street_is_not() {
    let st = stations();
    let hall = st[0].hall_centre;
    assert!(crate::metro::subway::in_station_rooms(&st, hall), "hall centre must be cut");
    assert!(!crate::metro::subway::in_station_rooms(&st, hall + Vec2::new(0.0, 400.0)));
}
