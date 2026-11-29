//! Unit tests for the R47-03 `--metro=wallback` flag (`metro_flags_r47.rs`). Kept in a sibling file.

use glam::{Vec2, Vec3};
use world::metro::subway::{SubwayStation, default_subway, station_contains_underground, subway_stations};
use world::metro::{MetroWorld, TowerSpot};

use super::metro_flags::{MetroSpot, metro_pose};
use super::metro_flags_r47::wall_back_numbers;

/// The wall distance may be this far off the design number (metres). // new: DECISIONS 2026-11-29 (test tolerance)
const DISTANCE_TOLERANCE_M: f32 = 0.01;

/// A New Halden world with the subway stations (same setup as the R46a flag tests).
fn test_metro_world() -> MetroWorld {
    let cfg = world::metro::MetroConfig::load_from_file(paths::repo_path("data/metro.json"))
        .expect("data/metro.json must load");
    let ground_y = 10.0;
    let site = world::metro::MetroSite {
        key: cfg.key.clone(),
        name: cfg.name.clone(),
        center: Vec2::new(6000.0, 0.0),
        yaw: 0.3,
        half_size: (cfg.size_blocks as f32 * cfg.block_size) * 0.5,
        ground_y,
    };
    let layout = world::metro::MetroLayout::generate(site.clone(), &cfg);
    let towers: Vec<TowerSpot> = world::metro::plan_towers(&layout, &cfg);
    let entrance = site.to_world(Vec2::new(0.0, site.half_size));
    let out = (entrance - site.center).normalize();
    let highway = world::metro::Highway {
        from_town: "blackwater".into(),
        points: vec![entrance + out * 500.0, entrance],
        width: cfg.highway.highway_width,
    };
    let highway_field = world::metro::HighwayHeightField::build(&highway, ground_y, &|_x, _z| ground_y, &cfg);
    let jam = world::metro::plan_jam(&highway, &layout, &cfg);
    let towers_by_block = world::metro::state::index_towers_by_block(&towers);
    let damage = world::metro::damage_sites(&layout, &towers, world::metro::default_damage());
    let look = world::metro::MetroLook::load_from_file(paths::repo_path("data/metro.json")).expect("look");
    MetroWorld { config: cfg, layout, towers, highway, highway_field, jam, look, towers_by_block, damage, car_walls: Default::default(), wire_lines: Default::default() }
}

/// The `centre` station of the test city.
fn centre_station(metro: &MetroWorld) -> SubwayStation {
    subway_stations(&metro.layout)
        .into_iter()
        .find(|s| s.id == "centre")
        .expect("the centre subway station")
}

#[test]
fn wallback_name_parses_to_the_wall_spot() {
    assert_eq!(MetroSpot::parse("wallback"), Some(MetroSpot::WallBack));
    assert_eq!(MetroSpot::parse("WallBack"), Some(MetroSpot::WallBack));
}

#[test]
fn wallback_pose_is_0_6_m_in_front_of_the_far_hall_wall_inside_the_hall() {
    let metro = test_metro_world();
    let st = centre_station(&metro);
    let data = default_subway();
    let pose = metro_pose(MetroSpot::WallBack, &metro, None, 0.0, 1.6).expect("wallback pose");

    // The far hall wall, on the same centre line as the pose.
    let far_wall_z = data.plan.hall_centre_m[1] + data.sizes.hall_m[1] * 0.5;
    let far_wall = st.to_world(Vec2::new(data.plan.hall_centre_m[0], far_wall_z));
    let from_wall = pose.pos.distance(far_wall);
    assert!((from_wall - wall_back_numbers().wall_back_from_wall_m).abs() <= DISTANCE_TOLERANCE_M, "{from_wall} m from the wall");

    // Inside the hall, underground, on the hall floor.
    let y = pose.y.expect("wallback pose sets the floor");
    assert!((y - st.hall_floor_y).abs() < 1e-4);
    assert!(station_contains_underground(&st, Vec3::new(pose.pos.x, y + 1.0, pose.pos.y)));
}

#[test]
fn wallback_pose_faces_the_stair_edge_within_5_degrees() {
    let metro = test_metro_world();
    let st = centre_station(&metro);
    let data = default_subway();
    let pose = metro_pose(MetroSpot::WallBack, &metro, None, 0.0, 1.6).expect("wallback pose");

    let stair_edge_z = data.plan.hall_centre_m[1] - data.sizes.hall_m[1] * 0.5;
    let stair = st.to_world(Vec2::new(data.plan.hall_centre_m[0], stair_edge_z));
    let to_stair = (stair - pose.pos).normalize();
    // Godot convention: forward = (-sin yaw, -cos yaw).
    let forward = Vec2::new(-pose.yaw.sin(), -pose.yaw.cos());
    let cos_angle = forward.dot(to_stair);
    assert!(cos_angle > 5.0f32.to_radians().cos(), "yaw {} is not facing the stair (cos {cos_angle})", pose.yaw);
}
