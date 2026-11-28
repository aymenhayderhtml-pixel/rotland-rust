//! Unit tests for the R46b tunnel `--metro=` flags (`metro_flags_r46b.rs`). Kept in a sibling file.

use glam::{Vec2, Vec3};
use world::metro::subway::subway_stations;
use world::metro::tunnel::{SubwayTunnel, point_at_fraction, subway_tunnels, tunnel_contains_underground, tunnel_length_m};
use world::metro::{MetroWorld, TowerSpot};

use super::metro_flags::{MetroPose, MetroSpot};
use super::metro_flags_r46b::{
    is_tunnel_spot, r46b_pose, tunnel_pose_numbers, tunnel_spot_flashlight, tunnel_spot_hour,
    tunnel_stand_fraction,
};

/// Distances and fractions may be this far off (metres or path fraction). // new: DECISIONS 2026-11-28 (test tolerance)
const DIST_TOLERANCE_M: f32 = 0.5;
/// A pose faces its target within 45 degrees (cosine). // new: DECISIONS 2026-11-28 (test tolerance)
const FACING_DOT_MIN: f32 = std::f32::consts::FRAC_1_SQRT_2;
/// The door and wreck views stand within this straight-line distance of their target (metres). // new: DECISIONS 2026-11-28 (test tolerance)
const TARGET_VIEW_MAX_M: f32 = 7.0;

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

/// The `centre_west` tunnel of the test city.
fn centre_west(metro: &MetroWorld) -> SubwayTunnel {
    let stations = subway_stations(&metro.layout);
    subway_tunnels(&stations)
        .into_iter()
        .find(|t| t.id == "centre_west")
        .expect("the centre_west tunnel")
}

/// The pose as a world point: x, feet height, z.
fn feet(pose: &MetroPose) -> Vec3 {
    Vec3::new(pose.pos.x, pose.y.expect("tunnel poses set the feet height"), pose.pos.y)
}

/// Forward vector of a yaw (AGENTS.md: forward = (-sin yaw, -cos yaw)), in world XZ.
fn forward(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}

#[test]
fn r46b_spot_names_parse_and_unknown_is_none() {
    assert_eq!(MetroSpot::parse("tunnel"), Some(MetroSpot::Tunnel));
    assert_eq!(MetroSpot::parse("TUNNEL_DOOR"), Some(MetroSpot::TunnelDoor));
    assert_eq!(MetroSpot::parse("tunnel_wreck"), Some(MetroSpot::TunnelWreck));
    assert_eq!(MetroSpot::parse("tunnel_dark"), Some(MetroSpot::TunnelDark));
    assert_eq!(MetroSpot::parse("tunnel_mouth"), Some(MetroSpot::TunnelMouth));
    assert_eq!(MetroSpot::parse("tunnel_out"), None);
    assert_eq!(MetroSpot::parse("subway_dark"), Some(MetroSpot::SubwayDark));
}

#[test]
fn r46b_tunnel_spots_start_at_the_right_hour_and_flashlight() {
    for spot in [MetroSpot::Tunnel, MetroSpot::TunnelDoor, MetroSpot::TunnelWreck, MetroSpot::TunnelMouth] {
        assert_eq!(tunnel_spot_hour(spot), 12.0, "{spot:?} is a day spot");
        assert!(tunnel_spot_flashlight(spot), "{spot:?} has the flashlight on");
    }
    assert_eq!(tunnel_spot_hour(MetroSpot::TunnelDark), 23.0);
    assert!(!tunnel_spot_flashlight(MetroSpot::TunnelDark));
    assert!(is_tunnel_spot(MetroSpot::TunnelDark));
    assert!(!is_tunnel_spot(MetroSpot::SubwayDark));
}

#[test]
fn r46b_every_tunnel_pose_stands_on_the_track_bed_inside_the_bore() {
    let metro = test_metro_world();
    let t = centre_west(&metro);
    let floor = t.centreline[0].y;
    for spot in [MetroSpot::Tunnel, MetroSpot::TunnelDoor, MetroSpot::TunnelWreck, MetroSpot::TunnelDark] {
        let pose = r46b_pose(spot, &metro).unwrap_or_else(|| panic!("{spot:?} has a pose"));
        let p = feet(&pose);
        assert!(tunnel_contains_underground(&t, p), "{spot:?} stands inside the bore: {p:?}");
        assert!((p.y - floor).abs() < 1e-3, "{spot:?} feet are at the track-bed floor: {}", p.y);
    }
}

#[test]
fn r46b_tunnel_and_dark_share_one_spot_and_look_along_the_path() {
    let metro = test_metro_world();
    let t = centre_west(&metro);
    let day = r46b_pose(MetroSpot::Tunnel, &metro).expect("tunnel pose");
    let dark = r46b_pose(MetroSpot::TunnelDark, &metro).expect("tunnel_dark pose");
    assert_eq!(day, dark);
    let f = tunnel_stand_fraction(MetroSpot::Tunnel, &t).expect("fraction");
    let ahead = point_at_fraction(&t, f + 0.05) - point_at_fraction(&t, f);
    let toward_end = Vec2::new(ahead.x, ahead.z).normalize();
    assert!(forward(day.yaw).dot(toward_end) > 0.99, "the tunnel spot faces west along the path");
}

#[test]
fn r46b_door_pose_is_five_metres_before_the_door_and_faces_it() {
    let metro = test_metro_world();
    let t = centre_west(&metro);
    let pose = r46b_pose(MetroSpot::TunnelDoor, &metro).expect("door pose");
    let f = tunnel_stand_fraction(MetroSpot::TunnelDoor, &t).expect("fraction");
    let total = tunnel_length_m(&t);
    let door_fraction = t.data.door_fraction;
    let view_m = tunnel_pose_numbers().tunnel_door_view_m;
    assert!(((door_fraction - f) * total - view_m).abs() < DIST_TOLERANCE_M, "5 m along the path before the door");
    let door = t.doors[0].at;
    let p = feet(&pose);
    // The door is on the far wall, the pose on the track bed: the straight distance is about 5.8 m.
    assert!(Vec2::new(door.x - p.x, door.z - p.z).length() < TARGET_VIEW_MAX_M, "the door is in view");
    let to_door = Vec2::new(door.x - p.x, door.z - p.z).normalize();
    assert!(forward(pose.yaw).dot(to_door) > FACING_DOT_MIN, "the pose faces the door");
}

#[test]
fn r46b_wreck_pose_is_ten_metres_before_the_wreck_and_faces_it() {
    let metro = test_metro_world();
    let t = centre_west(&metro);
    let pose = r46b_pose(MetroSpot::TunnelWreck, &metro).expect("wreck pose");
    let f = tunnel_stand_fraction(MetroSpot::TunnelWreck, &t).expect("fraction");
    let total = tunnel_length_m(&t);
    let view_m = tunnel_pose_numbers().tunnel_wreck_view_m;
    assert!(((t.data.wreck_fraction - f) * total - view_m).abs() < DIST_TOLERANCE_M, "10 m along the path before the wreck");
    let wreck = t.wreck.centre;
    let p = feet(&pose);
    let to_wreck = Vec2::new(wreck.x - p.x, wreck.z - p.z).normalize();
    assert!(forward(pose.yaw).dot(to_wreck) > FACING_DOT_MIN, "the pose faces the wreck");
}

#[test]
fn r46b_mouth_pose_is_twelve_metres_in_from_the_open_end_and_faces_the_mouth() {
    let metro = test_metro_world();
    let t = centre_west(&metro);
    let stations = subway_stations(&metro.layout);
    let pose = r46b_pose(MetroSpot::TunnelMouth, &metro).expect("mouth pose");
    let p = feet(&pose);
    let centre = stations.iter().find(|s| s.id == "centre").expect("centre station");
    let mouth = t.centreline[0];
    assert!((p.y - centre.platform_floor_y).abs() < 1e-3, "the feet are at platform height");
    assert!(Vec2::new(p.x - centre.centre.x, p.z - centre.centre.y).length() < 30.0, "on the centre platform");
    // Along the tunnel's first straight, the view stands 12 m before the mouth.
    let out = (point_at_fraction(&t, 0.01) - mouth).normalize();
    let along = Vec2::new(mouth.x - p.x, mouth.z - p.z).dot(Vec2::new(out.x, out.z));
    let view_m = tunnel_pose_numbers().tunnel_mouth_view_m;
    assert!((along - view_m).abs() < DIST_TOLERANCE_M, "12 m in from the open end: {along}");
    let to_mouth = Vec2::new(mouth.x - p.x, mouth.z - p.z).normalize();
    assert!(forward(pose.yaw).dot(to_mouth) > FACING_DOT_MIN, "the view faces the open mouth");
}

#[test]
fn r46b_map_lines_run_between_the_station_centres_of_each_tunnel() {
    let metro = test_metro_world();
    let stations = subway_stations(&metro.layout);
    let lines = rotland_ui::metro_ui::draw_map_tunnels::R46bMapLines::from_layout(&metro.layout);
    assert_eq!(lines.segments.len(), 2, "one line per tunnel");
    let centre = |id: &str| stations.iter().find(|s| s.id == id).expect("station").centre;
    assert_eq!(lines.segments[0], (centre("centre"), centre("west")));
    assert_eq!(lines.segments[1], (centre("centre"), centre("east")));
}

#[test]
fn r46b_flags_other_than_the_tunnel_spots_have_no_r46b_pose() {
    let metro = test_metro_world();
    assert!(r46b_pose(MetroSpot::SubwayDark, &metro).is_none());
    assert!(r46b_pose(MetroSpot::Edge, &metro).is_none());
}
