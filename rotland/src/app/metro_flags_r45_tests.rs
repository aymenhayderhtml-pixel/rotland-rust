//! Unit tests for the R45 `--metro=` flags (`metro_flags_r45.rs`). Kept in a sibling file.

use glam::Vec2;
use world::metro::park::{default_park, park_contains, park_pond_world, park_site};
use world::metro::stadium::{default_stadium, stadium_contains, stadium_site};
use world::metro::{MetroWorld, TowerSpot};

use super::metro_flags::{MetroSpot, metro_pose};
use super::metro_flags_r45::{POND_VIEW_OUT_M, STADIUM_DAY_VIEW_M, STADIUM_NIGHT_VIEW_M, spot_hour};

/// Pose distances may be this far off the design number (metres). // new: DECISIONS 2026-11-28 (test tolerance)
const DIST_TOLERANCE_M: f32 = 0.5;

/// A New Halden world with the R45 park and stadium (same setup as the R44 flag tests).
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

#[test]
fn r45_spot_names_parse_and_unknown_is_none() {
    assert_eq!(MetroSpot::parse("park"), Some(MetroSpot::Park));
    assert_eq!(MetroSpot::parse("PARK_POND"), Some(MetroSpot::ParkPond));
    assert_eq!(MetroSpot::parse("stadium"), Some(MetroSpot::Stadium));
    assert_eq!(MetroSpot::parse("stadium_in"), Some(MetroSpot::StadiumIn));
    assert_eq!(MetroSpot::parse("stadium_night"), Some(MetroSpot::StadiumNight));
    assert_eq!(MetroSpot::parse("stadium_out"), None);
    assert_eq!(MetroSpot::parse("garden"), None);
}

#[test]
fn r45_spot_hours() {
    for spot in [MetroSpot::Park, MetroSpot::ParkPond, MetroSpot::Stadium, MetroSpot::StadiumIn] {
        assert_eq!(spot_hour(spot), Some(12.0), "{spot:?}");
    }
    assert_eq!(spot_hour(MetroSpot::StadiumNight), Some(23.0));
    assert_eq!(spot_hour(MetroSpot::Core), None);
}

#[test]
fn park_pose_is_inside_the_park() {
    let metro = test_metro_world();
    let site = park_site(&metro.layout).expect("park site");
    let pose = metro_pose(MetroSpot::Park, &metro, None, 0.0, 1.6).expect("park pose");
    assert!(park_contains(&site, pose.pos), "park pose {} outside the park", pose.pos);
    assert!(pose.top.is_some(), "the park uses the top camera");
}

#[test]
fn park_pond_pose_is_just_past_the_pond_edge() {
    let metro = test_metro_world();
    let pond = park_pond_world(&metro).expect("pond");
    let radius = default_park().pond.radius_m;
    let pose = metro_pose(MetroSpot::ParkPond, &metro, None, 0.0, 1.6).expect("pond pose");
    let d = pose.pos.distance(pond);
    assert!(d > radius, "pose {d} m from the pond centre is inside the pond disc (radius {radius})");
    let gap = d - radius;
    assert!(
        (gap - POND_VIEW_OUT_M).abs() <= DIST_TOLERANCE_M,
        "pond edge gap {gap} m, want {POND_VIEW_OUT_M} m"
    );
}

#[test]
fn stadium_day_and_night_poses_stand_outside_near_the_north_gate() {
    let metro = test_metro_world();
    let site = stadium_site(&metro.layout).expect("stadium site");
    let gate = site.gates[0];
    for (spot, want) in [(MetroSpot::Stadium, STADIUM_DAY_VIEW_M), (MetroSpot::StadiumNight, STADIUM_NIGHT_VIEW_M)] {
        let pose = metro_pose(spot, &metro, None, 0.0, 1.6).expect("stadium pose");
        assert!(!stadium_contains(&site, pose.pos), "{spot:?} stands inside the stadium");
        let d = pose.pos.distance(gate);
        assert!(d <= 30.0, "{spot:?} is {d} m from the gate");
        assert!((d - want).abs() <= DIST_TOLERANCE_M, "{spot:?} is {d} m from the gate, want {want}");
    }
}

#[test]
fn stadium_in_pose_is_on_the_pitch() {
    let metro = test_metro_world();
    let site = stadium_site(&metro.layout).expect("stadium site");
    let pose = metro_pose(MetroSpot::StadiumIn, &metro, None, 0.0, 1.6).expect("pitch pose");
    let local = site.to_local(pose.pos);
    let half = default_stadium().pitch_half;
    assert!(local.x.abs() <= half[0] && local.y.abs() <= half[1], "pitch pose {local} off the pitch");
}
