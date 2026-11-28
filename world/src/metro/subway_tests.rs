//! Unit tests for `subway.rs` (R46a station layout).

use glam::{Vec2, Vec3};

use crate::metro::config::MetroConfig;
use crate::metro::layout::{MetroLayout, Reserved};
use crate::metro::place::MetroSite;
use crate::metro::subway::{
    SubwayLayout, default_subway, station_at, station_contains_underground, subway_stations,
};
use crate::metro::towers::plan_towers;

const TEST_GROUND_Y: f32 = 12.0;

fn test_layout() -> MetroLayout {
    let cfg = MetroConfig::load_from_file(paths::repo_path("data/metro.json"))
        .expect("data/metro.json must load");
    let site = MetroSite {
        key: cfg.key.clone(),
        name: cfg.name.clone(),
        center: Vec2::new(6000.0, 0.0),
        yaw: 0.3,
        half_size: cfg.size_blocks as f32 * cfg.block_size * 0.5,
        ground_y: TEST_GROUND_Y,
    };
    MetroLayout::generate(site, &cfg)
}

#[test]
fn default_subway_loads_and_has_three_stations() {
    let data = default_subway();
    assert_eq!(data.stations.len(), 3);
    assert_eq!(data.map_label, "Subway");
    let ids: Vec<&str> = data.stations.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["centre", "west", "east"]);
    assert!(data.depths.hall_floor_m > 0.0 && data.depths.platform_floor_m > data.depths.hall_floor_m);
    assert_eq!(data.sizes.train_cars, 3);
}

#[test]
fn bad_subway_json_is_rejected() {
    let good = std::fs::read_to_string(paths::repo_path("data/subway.json")).unwrap();
    // A platform above the hall is not allowed.
    let bad = good.replace("\"platformFloorM\": 8.0", "\"platformFloorM\": 2.0");
    assert!(SubwayLayout::from_json(&bad).is_err());
    // Kiosk edges off the 2 m grid are not allowed.
    let off_grid = good.replace("[[-8, 20], [8, 20]]", "[[-7, 20], [8, 20]]");
    assert!(SubwayLayout::from_json(&off_grid).is_err());
}

#[test]
fn three_stations_are_built_and_the_centre_sits_on_the_reserved_block() {
    let layout = test_layout();
    let stations = subway_stations(&layout);
    assert_eq!(stations.len(), 3);
    let centre_block = layout.block_at(16, 16).expect("block (16,16) present");
    assert_eq!(centre_block.reserved, Some(Reserved::Subway));
    let st = stations.iter().find(|s| s.id == "centre").unwrap();
    let local = layout.site.to_local(st.centre);
    let (min, max) = centre_block.rect;
    assert!(local.x >= min.x - 2.0 && local.x <= max.x + 2.0, "centre x {local:?}");
    assert!(local.y >= min.y - 2.0 && local.y <= max.y + 2.0, "centre y {local:?}");
}

#[test]
fn station_depths_use_the_flat_ground_height() {
    let layout = test_layout();
    let data = default_subway();
    for st in subway_stations(&layout) {
        assert_eq!(st.ground_y, TEST_GROUND_Y, "ground_y must come from the site, not sampled");
        assert!((st.hall_floor_y - (TEST_GROUND_Y - data.depths.hall_floor_m)).abs() < 1e-4);
        assert!((st.platform_floor_y - (TEST_GROUND_Y - data.depths.platform_floor_m)).abs() < 1e-4);
    }
}

#[test]
fn station_at_finds_the_centre_and_not_500m_away() {
    let layout = test_layout();
    let stations = subway_stations(&layout);
    let centre = stations.iter().find(|s| s.id == "centre").unwrap();
    let found = station_at(&stations, centre.centre).expect("centre must be inside a station");
    assert_eq!(found.id, "centre");
    assert!(station_at(&stations, centre.centre + Vec2::new(500.0, 0.0)).is_none());
}

#[test]
fn underground_is_the_hall_below_the_street_and_not_the_kiosk_top() {
    let layout = test_layout();
    let stations = subway_stations(&layout);
    let st = stations.iter().find(|s| s.id == "centre").unwrap();
    let hall_below = Vec3::new(st.hall_centre.x, st.hall_floor_y + 1.0, st.hall_centre.y);
    assert!(station_contains_underground(st, hall_below));
    let kiosk_top = Vec3::new(st.entrances[0].x, st.ground_y, st.entrances[0].y);
    assert!(!station_contains_underground(st, kiosk_top), "the kiosk top is above ground");
    let street = Vec3::new(st.centre.x + 500.0, st.ground_y - 5.0, st.centre.y);
    assert!(!station_contains_underground(st, street));
}

/// Separating-axis test: an axis-aligned rect (`amin..amax`) against a rect of `half` size at
/// `centre`, turned by `yaw`. True when they overlap.
fn rect_overlap(amin: Vec2, amax: Vec2, centre: Vec2, half: Vec2, yaw: f32) -> bool {
    let (s, c) = yaw.sin_cos();
    let u = Vec2::new(c, s);
    let v = Vec2::new(-s, c);
    let corners = |p: Vec2, ax: Vec2, ay: Vec2| {
        [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)]
            .map(|(sx, sy)| p + ax * (sx * half.x) + ay * (sy * half.y))
    };
    let tower = corners(centre, u, v);
    let kiosk = [amin, Vec2::new(amax.x, amin.y), amax, Vec2::new(amin.x, amax.y)];
    let axes = [Vec2::X, Vec2::Y, u, v];
    axes.iter().all(|n| {
        let (a0, a1) = project(&kiosk, *n);
        let (b0, b1) = project(&tower, *n);
        a0 <= b1 && b0 <= a1
    })
}

fn project(pts: &[Vec2], axis: Vec2) -> (f32, f32) {
    pts.iter().fold((f32::MAX, f32::MIN), |(lo, hi), p| {
        let d = p.dot(axis);
        (lo.min(d), hi.max(d))
    })
}

#[test]
fn kiosks_do_not_touch_any_tower_footprint() {
    let layout = test_layout();
    let cfg = MetroConfig::load_from_file(paths::repo_path("data/metro.json")).unwrap();
    let towers = plan_towers(&layout, &cfg);
    for st in subway_stations(&layout) {
        for shaft in &st.shafts {
            for t in &towers {
                // Tower parts place their footprint with `tower_parts.rs` (local -> world uses the
                // turn by -yaw), so the footprint is turned by -yaw here.
                let overlap = rect_overlap(shaft.cut_min, shaft.cut_max, t.pos, t.half, -t.yaw);
                assert!(
                    !overlap,
                    "kiosk of {} {:?}..{:?} overlaps tower {:?} half {:?} yaw {} kind {:?}",
                    st.id, shaft.cut_min, shaft.cut_max, t.pos, t.half, t.yaw, t.kind
                );
            }
        }
    }
}

#[test]
fn every_station_has_two_entrances_with_matching_shafts() {
    let layout = test_layout();
    for st in subway_stations(&layout) {
        assert_eq!(st.shafts.len(), 2, "station {}", st.id);
        assert_eq!(st.entrances[0], st.shafts[0].kiosk);
        assert_eq!(st.entrances[1], st.shafts[1].kiosk);
        assert_eq!(st.train_car_centres.len(), 3);
        assert!(st.footprint_min.x < st.footprint_max.x && st.footprint_min.y < st.footprint_max.y);
    }
}

#[test]
fn shell_ceilings_leave_the_shafts_open() {
    let layout = test_layout();
    for st in subway_stations(&layout) {
        for (model, pos, _) in crate::metro::subway_props::station_pieces(&st, [false, false]) {
            if model != "subway_ceiling_segment" {
                continue;
            }
            for shaft in &st.shafts {
                let inside = pos.x >= shaft.cut_min.x
                    && pos.x <= shaft.cut_max.x
                    && pos.z >= shaft.cut_min.y
                    && pos.z <= shaft.cut_max.y;
                assert!(!inside, "{} ceiling at {pos:?} covers the shaft of {}", st.id, shaft.kiosk);
            }
        }
    }
}
