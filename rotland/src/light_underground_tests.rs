//! Unit tests for `light_underground.rs` (R46a darkness under the subway stations).

use engine::render::{Lighting, SpotLight};
use glam::{Vec2, Vec3};
use world::metro::subway::{SubwayStation, subway_stations};

use crate::light::at_hour;
use crate::light_underground::{SubwayDarkConfig, is_underground, underground_lighting};

const TEST_GROUND_Y: f32 = 10.0;

fn stations() -> Vec<SubwayStation> {
    let cfg = world::metro::MetroConfig::load_from_file(paths::repo_path("data/metro.json"))
        .expect("data/metro.json must load");
    let site = world::metro::MetroSite {
        key: cfg.key.clone(),
        name: cfg.name.clone(),
        center: Vec2::new(6000.0, 0.0),
        yaw: 0.3,
        half_size: (cfg.size_blocks as f32 * cfg.block_size) * 0.5,
        ground_y: TEST_GROUND_Y,
    };
    let layout = world::metro::MetroLayout::generate(site, &cfg);
    subway_stations(&layout)
}

fn flashlight() -> SpotLight {
    SpotLight {
        position: Vec3::new(1.0, 2.0, 3.0),
        direction: Vec3::NEG_Z,
        range: 25.0,
        angle_deg: 30.0,
        color: Vec3::ONE,
        energy: 3.0,
    }
}

fn noon_with_flashlight() -> Lighting {
    at_hour(12.0, Some(flashlight()))
}

#[test]
fn dark_config_loads_from_the_repo_with_the_hint_text() {
    let cfg = SubwayDarkConfig::from_repo().expect("data/subway_dark.json must load");
    assert_eq!(cfg.hint_text, "Too dark. Press F for the flashlight.");
    assert_eq!(cfg.sun_energy, 0.0);
    assert_eq!(cfg.moon_energy, 0.0);
}

#[test]
fn underground_lighting_turns_sun_moon_sky_and_ambient_dark() {
    let cfg = SubwayDarkConfig::from_repo().unwrap();
    let mut light = noon_with_flashlight();
    assert!(light.sun_energy > 0.0, "noon has sun before the override");
    underground_lighting(&mut light, &cfg);
    assert_eq!(light.sun_energy, cfg.sun_energy);
    assert_eq!(light.moon_energy, cfg.moon_energy);
    assert_eq!(light.ambient_energy, cfg.ambient_energy);
    assert_eq!(light.sky_top, Vec3::from(cfg.sky_top));
    assert_eq!(light.sky_horizon, Vec3::from(cfg.sky_horizon));
    assert_eq!(light.fog_begin, cfg.fog_begin);
    assert_eq!(light.fog_end, cfg.fog_end);
    assert_eq!(light.fog_color, Vec3::from(cfg.fog_color));
}

#[test]
fn underground_background_sky_and_ground_paint_go_black() {
    // R46b: gaps in the station walls showed the noon ground paint as a pale patch.
    let cfg = SubwayDarkConfig::from_repo().unwrap();
    let mut light = noon_with_flashlight();
    assert_eq!(light.sky_strength, 1.0, "full sky above ground");
    underground_lighting(&mut light, &cfg);
    assert_eq!(light.sky_strength, 0.0);
}

#[test]
fn underground_lighting_keeps_the_flashlight_spot() {
    let cfg = SubwayDarkConfig::from_repo().unwrap();
    let mut light = noon_with_flashlight();
    underground_lighting(&mut light, &cfg);
    assert_eq!(light.spots[0], Some(flashlight()));
}

#[test]
fn underground_lighting_is_idempotent() {
    let cfg = SubwayDarkConfig::from_repo().unwrap();
    let mut once = noon_with_flashlight();
    underground_lighting(&mut once, &cfg);
    let mut twice = once;
    underground_lighting(&mut twice, &cfg);
    assert_eq!(once.sun_energy, twice.sun_energy);
    assert_eq!(once.ambient_energy, twice.ambient_energy);
    assert_eq!(once.sky_top, twice.sky_top);
    assert_eq!(once.fog_end, twice.fog_end);
    assert_eq!(once.spots[0], twice.spots[0]);
}

#[test]
fn bad_dark_config_is_rejected() {
    assert!(SubwayDarkConfig::from_json("{ \"sunEnergy\": 1.0 }").is_err());
}

#[test]
fn is_underground_is_true_in_the_hall_and_false_on_the_street() {
    let stations = stations();
    let st = &stations[0];
    let in_hall = Vec3::new(st.hall_centre.x, st.hall_floor_y + 1.0, st.hall_centre.y);
    assert!(is_underground(&stations, in_hall));
    let street = Vec3::new(st.centre.x, st.ground_y + 1.0, st.centre.y);
    assert!(!is_underground(&stations, street));
    let far = Vec3::new(st.centre.x + 5000.0, st.hall_floor_y, st.centre.y);
    assert!(!is_underground(&stations, far));
}

// R46b: tunnels count as underground (the same dark rule as the stations).
#[test]
fn tunnel_bore_below_the_street_is_underground() {
    use crate::light_underground::underground_in_subway;
    use world::metro::tunnel::{point_at_fraction, subway_tunnels};
    let st = stations();
    let tu = subway_tunnels(&st);
    assert_eq!(tu.len(), 2, "both tunnels are built");
    let t = &tu[0];
    let p = point_at_fraction(t, 0.5);
    assert!(underground_in_subway(&st, &tu, p), "bore floor is underground");
    let at_street = Vec3::new(p.x, t.street_y, p.z);
    assert!(!underground_in_subway(&st, &tu, at_street), "same XZ at street height is not");
}

#[test]
fn tunnel_walls_and_outside_are_not_tunnel_underground() {
    use world::metro::tunnel::{point_at_fraction, subway_tunnels, tunnel_contains_underground};
    let st = stations();
    let tu = subway_tunnels(&st);
    let t = &tu[0];
    let mid = point_at_fraction(t, 0.5);
    let dir = (t.centreline[1] - t.centreline[0]).normalize();
    // Unit lateral in XZ (walkway side is +z in the tunnel frame, see tunnel_path.rs `lat`).
    let side = Vec3::new(-dir.z, 0.0, dir.x).normalize();
    // 4 m off the centreline: outside the 6 m bore (half width 3 m).
    assert!(!tunnel_contains_underground(t, mid + side * 4.0), "4 m off the centre is outside the bore");
    assert!(!tunnel_contains_underground(t, mid - side * 4.0), "4 m off the centre on the far side too");
}

// Station ceiling lamps: six warm spots over the hall, inside the station footprint, under the ceiling.
#[test]
fn station_lamps_hang_over_the_hall_inside_the_station() {
    use crate::light_underground::station_lamp_lights;
    let stations = stations();
    let st = &stations[0];
    let cfg = SubwayDarkConfig::from_repo().expect("data/subway_dark.json must load").station_lamps;
    let lamps = station_lamp_lights(st, &cfg);
    assert_eq!(lamps.len(), cfg.offsets_m.len());
    for l in &lamps {
        assert!((l.position.y - (st.hall_floor_y + cfg.ceiling_m)).abs() < 1e-4, "lamp sits at the ceiling");
        assert!(is_underground(&stations, Vec3::new(l.position.x, st.hall_floor_y + 1.0, l.position.z)));
        assert_eq!(l.direction, Vec3::NEG_Y);
    }
    // The lamps spread over the hall: the first and the last are at least 10 m apart.
    let spread = lamps[0].position.distance(lamps[lamps.len() - 1].position);
    assert!(spread > 10.0, "lamps spread over the hall: {spread}");
}
