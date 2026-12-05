//! R61-10 tests: the mini-map noise rings take their numbers from the data, and their screen spot is right.

use game::map::NoiseKind;
use glam::{Vec2, Vec3};

use crate::app::minimap_noise::{MinimapRings, gun_ring_from, load_ring_colors, load_ring_config, ring_screen_offset};

#[test]
fn noise_wiring_gun_shot_makes_a_gun_ring() {
    let (xz, radius) = gun_ring_from(Vec3::new(3.0, 1.5, 4.0), 20.0);
    assert_eq!(xz, Vec2::new(3.0, 4.0));
    assert_eq!(radius, 20.0);

    let mut rings = MinimapRings::default();
    rings.push_gun(Vec3::new(3.0, 1.5, 4.0), 20.0);
    let list = rings.pool().expect("pool loads from data/noise_rings.json").rings();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].kind, NoiseKind::Gun);
    assert_eq!(list[0].position, Vec2::new(3.0, 4.0));
}

#[test]
fn noise_wiring_car_events_make_car_rings() {
    let mut rings = MinimapRings::default();
    rings.push_car_events(&[(Vec3::new(1.0, 0.0, 2.0), 40.0), (Vec3::new(-5.0, 0.0, 0.0), 80.0)]);
    let list = rings.pool().expect("pool loads").rings();
    assert_eq!(list.len(), 2);
    assert!(list.iter().all(|r| r.kind == NoiseKind::Car));
    assert_eq!(list[1].radius, 80.0);
}

#[test]
fn noise_wiring_screams_use_scream_radius() {
    let mut rings = MinimapRings::default();
    rings.push_scream(Vec3::new(7.0, 0.0, -2.0), 17.5);
    let list = rings.pool().expect("pool loads").rings();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].kind, NoiseKind::Scream);
    assert_eq!(list[0].radius, 17.5);
    assert_eq!(list[0].position, Vec2::new(7.0, -2.0));
}

#[test]
fn noise_wiring_pool_cap_holds_under_a_burst() {
    let cap = load_ring_config().expect("cap from data/noise_rings.json").cap;
    let mut rings = MinimapRings::default();
    for i in 0..100 {
        rings.push_gun(Vec3::new(i as f32, 0.0, 0.0), 10.0);
    }
    assert_eq!(rings.pool().expect("pool loads").rings().len(), cap);
}

#[test]
fn noise_wiring_screen_position_is_relative_to_player() {
    let player = Vec2::new(100.0, -50.0);
    assert_eq!(ring_screen_offset(player, player, 2.0), Vec2::ZERO);
    let east = ring_screen_offset(player + Vec2::new(10.0, 0.0), player, 2.0);
    assert!((east.x - 20.0).abs() < 1e-4);
    assert!(east.y.abs() < 1e-4);
}

#[test]
fn noise_wiring_colors_load_from_json() {
    load_ring_colors().expect("colours load");
    let text = std::fs::read_to_string(paths::repo_path("data/noise_rings.json")).expect("data file");
    let value: serde_json::Value = serde_json::from_str(&text).expect("valid json");
    assert_eq!(value["colors"].as_object().map(|m| m.len()), Some(3));
}
