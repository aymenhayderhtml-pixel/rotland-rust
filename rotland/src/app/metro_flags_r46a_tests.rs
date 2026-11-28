//! Unit tests for the R46a subway `--metro=` flags (`metro_flags_r46a.rs`). Kept in a sibling file.

use glam::{Vec2, Vec3};
use world::metro::subway::{SubwayStation, default_subway, station_at, station_contains_underground, subway_stations};
use world::metro::{MetroWorld, TowerSpot};

use super::metro_flags::{MetroSpot, metro_pose};
use super::metro_flags_r46a::{is_subway_spot, spot_flashlight, spot_hour};

/// Pose heights may be this far off the design number (metres). // new: DECISIONS 2026-11-28 (test tolerance)
const HEIGHT_TOLERANCE_M: f32 = 0.05;

/// A New Halden world with the R46a subway stations (same setup as the R45 flag tests).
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
fn r46a_spot_names_parse_and_unknown_is_none() {
    assert_eq!(MetroSpot::parse("subway"), Some(MetroSpot::Subway));
    assert_eq!(MetroSpot::parse("SUBWAY_HALL"), Some(MetroSpot::SubwayHall));
    assert_eq!(MetroSpot::parse("subway_platform"), Some(MetroSpot::SubwayPlatform));
    assert_eq!(MetroSpot::parse("subway_train"), Some(MetroSpot::SubwayTrain));
    assert_eq!(MetroSpot::parse("subway_dark"), Some(MetroSpot::SubwayDark));
    assert_eq!(MetroSpot::parse("subway_out"), None);
    assert_eq!(MetroSpot::parse("metro"), None);
}

#[test]
fn r46a_spot_hours() {
    for spot in [MetroSpot::Subway, MetroSpot::SubwayHall, MetroSpot::SubwayPlatform, MetroSpot::SubwayTrain] {
        assert_eq!(spot_hour(spot), 12.0, "{spot:?}");
    }
    assert_eq!(spot_hour(MetroSpot::SubwayDark), 23.0);
}

#[test]
fn r46a_flashlight_is_off_only_for_street_and_dark() {
    assert!(!spot_flashlight(MetroSpot::Subway));
    assert!(!spot_flashlight(MetroSpot::SubwayDark));
    assert!(spot_flashlight(MetroSpot::SubwayHall));
    assert!(spot_flashlight(MetroSpot::SubwayPlatform));
    assert!(spot_flashlight(MetroSpot::SubwayTrain));
    assert!(is_subway_spot(MetroSpot::SubwayDark));
    assert!(!is_subway_spot(MetroSpot::Park));
}

#[test]
fn hall_and_dark_poses_are_inside_the_centre_station_underground() {
    let metro = test_metro_world();
    let st = centre_station(&metro);
    for spot in [MetroSpot::SubwayHall, MetroSpot::SubwayDark] {
        let pose = metro_pose(spot, &metro, None, 0.0, 1.6).expect("hall pose");
        let y = pose.y.expect("hall pose sets the floor");
        assert!(station_contains_underground(&st, Vec3::new(pose.pos.x, y + 1.0, pose.pos.y)), "{spot:?} at {}", pose.pos);
        let stations = subway_stations(&metro.layout);
        let found = station_at(&stations, pose.pos).map(|s| s.id.as_str());
        assert_eq!(found, Some("centre"), "{spot:?}");
    }
}

#[test]
fn platform_pose_is_on_the_platform_floor() {
    let metro = test_metro_world();
    let st = centre_station(&metro);
    let pose = metro_pose(MetroSpot::SubwayPlatform, &metro, None, 0.0, 1.6).expect("platform pose");
    let y = pose.y.expect("platform pose sets the floor");
    assert!((y - st.platform_floor_y).abs() < HEIGHT_TOLERANCE_M, "platform floor {y}");
    // Feet on the floor: the eye (1 m above the feet) sits within 3 m of the design eye level.
    assert!((y - (st.platform_floor_y + 1.0)).abs() <= 3.0, "platform pose Y {y}");
    // 10 m along the platform from the stair foot (the foot is on the platform edge at z = platform half depth).
    let foot = st.to_world(Vec2::new(0.0, default_subway().plan.platform_centre_m[1] + default_subway().sizes.platform_m[1] * 0.5));
    let along = (pose.pos - foot).length();
    assert!((along - default_subway().flag_poses.platform_stair_m).abs() < 0.5, "distance to stair foot {along}");
}

#[test]
fn street_pose_is_on_the_surface_near_the_first_kiosk() {
    let metro = test_metro_world();
    let st = centre_station(&metro);
    let pose = metro_pose(MetroSpot::Subway, &metro, None, 0.0, 1.6).expect("street pose");
    assert!(pose.y.is_none(), "the street pose uses the surface ground");
    assert!(!station_contains_underground(&st, Vec3::new(pose.pos.x, st.ground_y, pose.pos.y)));
    let near = pose.pos.distance(st.entrances[0]);
    assert!(near <= 10.0, "street pose {near} m from the kiosk");
}

#[test]
fn train_pose_stands_in_front_of_the_first_car_door() {
    let metro = test_metro_world();
    let st = centre_station(&metro);
    let pose = metro_pose(MetroSpot::SubwayTrain, &metro, None, 0.0, 1.6).expect("train pose");
    let car = st.train_car_centres[0];
    // Outside the car: half a car width (the platform-side wall) plus trainDoorM from the car centre.
    let data = default_subway();
    let expected = data.sizes.car_width_m * 0.5 + data.flag_poses.train_door_m;
    assert!((pose.pos.distance(car) - expected).abs() < 0.05, "train pose {} is not in front of the door of {}", pose.pos, car);
    let y = pose.y.expect("train pose sets the floor");
    assert!((y - st.platform_floor_y).abs() < HEIGHT_TOLERANCE_M);
}
