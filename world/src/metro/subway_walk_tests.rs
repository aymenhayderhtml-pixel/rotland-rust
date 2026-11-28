//! Unit tests for `subway_walk.rs` (R46a station colliders and the walk route).

use glam::{Vec2, Vec3};

use crate::metro::config::MetroConfig;
use crate::metro::layout::MetroLayout;
use crate::metro::place::MetroSite;
use crate::metro::subway::{SubwayStation, default_subway, subway_stations};
use crate::metro::subway_walk::{RAMP_MAX_DEG, slope_deg, station_colliders, walk_path};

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
    let layout = MetroLayout::generate(site, &cfg);
    subway_stations(&layout)
}

/// Axis-aligned bounds of one collider point set (boxes are exact; ramps are conservative).
fn bounds(pts: &[[f32; 3]]) -> (Vec3, Vec3) {
    let mut lo = Vec3::splat(f32::MAX);
    let mut hi = Vec3::splat(f32::MIN);
    for p in pts {
        let v = Vec3::from_array(*p);
        lo = lo.min(v);
        hi = hi.max(v);
    }
    (lo, hi)
}

fn inside(pts: &[[f32; 3]], p: Vec3) -> bool {
    let (lo, hi) = bounds(pts);
    p.cmpge(lo).all() && p.cmple(hi).all()
}

#[test]
fn every_station_has_colliders_and_no_empty_point_set() {
    for st in stations() {
        let cols = station_colliders(&st);
        assert!(!cols.is_empty(), "station {} has no colliders", st.id);
        for c in &cols {
            assert!(!c.is_empty(), "station {} has an empty collider", st.id);
            assert!(c.len() <= 64, "collider with {} points is too big", c.len());
        }
    }
}

#[test]
fn every_station_has_walkable_floors_at_the_right_heights() {
    for st in stations() {
        let cols = station_colliders(&st);
        let hall_top = cols.iter().any(|c| {
            let (lo, hi) = bounds(c);
            (hi.y - st.hall_floor_y).abs() < 1e-3 && lo.y < st.hall_floor_y && inside(c, Vec3::new(st.hall_centre.x, st.hall_floor_y - 0.05, st.hall_centre.y))
        });
        assert!(hall_top, "station {} has no hall floor under its hall centre", st.id);
        let plat_top = cols.iter().any(|c| {
            (bounds(c).1.y - st.platform_floor_y).abs() < 1e-3
                && inside(c, Vec3::new(st.platform_centre.x, st.platform_floor_y - 0.05, st.platform_centre.y))
        });
        assert!(plat_top, "station {} has no platform floor under its centre", st.id);
    }
}

#[test]
fn stair_ramps_join_the_street_hall_and_platform() {
    for st in stations() {
        let path = walk_path(&st);
        assert!((path[1].y - st.ground_y).abs() < 1e-4, "shaft top must be at street level");
        assert!((path[2].y - st.hall_floor_y).abs() < 1e-4, "shaft bottom must meet the hall floor");
        assert!((path[4].y - st.platform_floor_y).abs() < 1e-4, "stair foot must meet the platform");
        assert!((path[5].y - st.platform_floor_y).abs() < 1e-4);
    }
}

#[test]
fn path_from_street_to_platform_is_walkable() {
    let data = default_subway();
    for st in stations() {
        let path = walk_path(&st);
        for pair in path.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let run = Vec2::new(b.x - a.x, b.z - a.z).length();
            let slope = slope_deg(a, b);
            if (b.y - a.y).abs() < 1e-4 {
                assert!(run < 20.0, "flat walk step too long in {}", st.id);
            } else {
                // Ramps: the stair and the shaft. Only these may leave the floor, and never steeper
                // than RAMP_MAX_DEG.
                assert!(slope <= RAMP_MAX_DEG, "{} ramp at {slope} deg", st.id);
                assert!(slope > 0.0);
            }
        }
        // Stair run = the gap between the hall edge and the platform edge (6 m in the data).
        let p = data.plan;
        let gap = (p.hall_centre_m[1] - data.sizes.hall_m[1] * 0.5)
            - (p.platform_centre_m[1] + data.sizes.platform_m[1] * 0.5);
        let stair = Vec2::new(path[4].x - path[3].x, path[4].z - path[3].z).length();
        assert!((stair - gap).abs() < 1e-3);
        assert!(slope_deg(path[3], path[4]) <= RAMP_MAX_DEG);
    }
}

#[test]
fn train_car_has_a_door_gap_no_narrower_than_the_data() {
    let data = default_subway();
    let gap = data.sizes.door_gap_m;
    for st in stations() {
        let cols = station_colliders(&st);
        let y = st.platform_floor_y + 1.0;
        // Station-frame axes in world XZ: `side` runs along the car, `toward_platform` out of it.
        let side = st.to_world(Vec2::X) - st.centre;
        let toward_platform = st.to_world(Vec2::Y) - st.centre;
        for car in &st.train_car_centres {
            // The car centre is 1.4 m from the door wall. Step to the wall band (0.15 m inside it).
            let to_wall = toward_platform * (data.sizes.car_width_m * 0.5 - 0.15);
            let door = *car + to_wall;
            let beside = door - side * (gap * 0.5 + 0.2);
            let at = |p: Vec2| Vec3::new(p.x, y, p.y);
            assert!(!cols.iter().any(|c| inside(c, at(door))), "the door must be open in {}", st.id);
            assert!(cols.iter().any(|c| inside(c, at(beside))), "the wall beside the door is solid in {}", st.id);
        }
    }
}

#[test]
fn colliders_have_no_nan_points() {
    for st in stations() {
        for c in station_colliders(&st) {
            for p in c {
                assert!(p.iter().all(|v| v.is_finite()), "non-finite point in {}", st.id);
            }
        }
    }
}
