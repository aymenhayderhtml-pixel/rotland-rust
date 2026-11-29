//! Unit tests for the R47-03 `--metro=wallback` flag (`metro_flags_r47.rs`). Kept in a sibling file.

use glam::{Vec2, Vec3};
use world::metro::subway::{SubwayStation, default_subway, station_contains_underground, subway_stations};
use world::metro::{MetroWorld, TowerSpot};

use super::metro_flags::{MetroSpot, metro_pose};
use super::metro_flags_r47::{open_strip_z, wall_back_numbers};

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
fn wallback_pose_is_its_set_distance_from_the_side_hall_wall_inside_the_hall() {
    let metro = test_metro_world();
    let st = centre_station(&metro);
    let data = default_subway();
    let pose = metro_pose(MetroSpot::WallBack, &metro, None, 0.0, 1.6).expect("wallback pose");

    // The solid +x end wall of the hall, on the same line as the pose.
    let side_wall_x = data.plan.hall_centre_m[0] + data.sizes.hall_m[0] * 0.5;
    let far_wall = st.to_world(Vec2::new(side_wall_x, open_strip_z(&st)));
    let from_wall = pose.pos.distance(far_wall);
    assert!((from_wall - wall_back_numbers().wall_back_from_wall_m).abs() <= DISTANCE_TOLERANCE_M, "{from_wall} m from the wall");

    // Inside the hall, underground, on the hall floor.
    let y = pose.y.expect("wallback pose sets the floor");
    assert!((y - st.hall_floor_y).abs() < 1e-4);
    assert!(station_contains_underground(&st, Vec3::new(pose.pos.x, y + 1.0, pose.pos.y)));
}

#[test]
fn wallback_pose_faces_along_the_hall_within_5_degrees() {
    let metro = test_metro_world();
    let st = centre_station(&metro);
    let data = default_subway();
    let pose = metro_pose(MetroSpot::WallBack, &metro, None, 0.0, 1.6).expect("wallback pose");

    let ahead = st.to_world(Vec2::new(data.plan.hall_centre_m[0], open_strip_z(&st)));
    let to_ahead = (ahead - pose.pos).normalize();
    // Godot convention: forward = (-sin yaw, -cos yaw).
    let forward = Vec2::new(-pose.yaw.sin(), -pose.yaw.cos());
    let cos_angle = forward.dot(to_ahead);
    assert!(cos_angle > 5.0f32.to_radians().cos(), "yaw {} is not facing along the hall (cos {cos_angle})", pose.yaw);
}

#[test]
fn wallback_view_along_the_hall_has_no_station_wall_close_ahead() {
    let metro = test_metro_world();
    let st = centre_station(&metro);
    let data = default_subway();
    let pose = metro_pose(MetroSpot::WallBack, &metro, None, 0.0, 1.6).expect("wallback pose");
    let mut physics = physics::PhysicsWorld::new();
    let walls = world::metro::subway_wall_solids::wall_colliders(&st, [false, false]);
    for hull in world::metro::subway_walk::station_colliders(&st).into_iter().chain(walls) {
        physics.add_static_deferred(&[hull], Vec3::ZERO, 0.0, 1.0);
    }
    physics.update_broad_phase();
    let eye = Vec3::new(pose.pos.x, st.hall_floor_y + 1.6, pose.pos.y);
    let forward = Vec3::new(-pose.yaw.sin(), 0.0, -pose.yaw.cos());
    // Nothing between the player and at least the middle of the hall.
    let half_hall = data.sizes.hall_m[0] * 0.5 - wall_back_numbers().wall_back_from_wall_m;
    let hit = physics.raycast(eye, forward, half_hall);
    assert!(hit.is_none(), "a wall is only {:?} m ahead", hit.map(|h| h.distance));
}
