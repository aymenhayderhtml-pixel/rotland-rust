//! Tests for the map pins (R56-06): the death spot and parked-car pins.

use game::map::{collect_markers, MapMarkerKind, MapState};
use glam::{Vec2, Vec3};

fn count_kind(state: &MapState, kind: MapMarkerKind) -> Vec<Vec2> {
    collect_markers(state, std::iter::empty(), &[])
        .into_iter()
        .filter(|m| m.kind == kind)
        .map(|m| m.position)
        .collect()
}

#[test]
fn map_pins_death_spot_is_set_and_replaced() {
    let mut state = MapState::new();
    state.note_death(Vec2::new(10.0, 20.0));
    state.note_death(Vec2::new(-30.0, 45.0));

    assert_eq!(state.death_spot, Some(Vec2::new(-30.0, 45.0)));
    assert_eq!(count_kind(&state, MapMarkerKind::Death), vec![Vec2::new(-30.0, 45.0)]);
}

#[test]
fn map_pins_death_spot_saves_and_loads() {
    let mut state = MapState::new();
    state.note_death(Vec2::new(12.5, -7.25));

    let saved = state.to_save();
    assert_eq!(saved["death"]["x"].as_f64(), Some(12.5));
    assert_eq!(saved["death"]["z"].as_f64(), Some(-7.25));

    let mut loaded = MapState::new();
    loaded.from_save(&saved);
    assert_eq!(loaded.death_spot, Some(Vec2::new(12.5, -7.25)));
}

#[test]
fn map_pins_old_save_without_cars_loads() {
    let old = serde_json::json!({
        "explored": {},
        "found": [],
        "death": { "x": 3.0, "z": 4.0 }
    });
    let mut state = MapState::new();
    state.note_parked_car(Vec2::new(1.0, 1.0));
    state.from_save(&old);

    assert!(state.parked_cars.is_empty());
    assert_eq!(state.death_spot, Some(Vec2::new(3.0, 4.0)));
}

#[test]
fn map_pins_parked_car_pin_added_once() {
    let mut state = MapState::new();
    assert!(state.note_parked_car(Vec2::new(50.0, 60.0)));
    assert!(!state.note_parked_car(Vec2::new(50.0, 60.0)));
    assert!(!state.note_parked_car(Vec2::new(50.4, 60.0)), "within 1 m is the same car");
    assert!(state.note_parked_car(Vec2::new(55.0, 60.0)));

    assert_eq!(state.parked_cars.len(), 2);
    assert_eq!(count_kind(&state, MapMarkerKind::Car).len(), 2);
}

#[test]
fn map_pins_parked_car_round_trip() {
    let mut state = MapState::new();
    state.note_parked_car(Vec2::new(-120.0, 80.5));
    state.note_parked_car(Vec2::new(14.0, -3.0));

    let saved = state.to_save();
    let mut loaded = MapState::new();
    loaded.from_save(&saved);

    assert_eq!(loaded.parked_cars, vec![Vec2::new(-120.0, 80.5), Vec2::new(14.0, -3.0)]);
    assert_eq!(
        count_kind(&loaded, MapMarkerKind::Car),
        vec![Vec2::new(-120.0, 80.5), Vec2::new(14.0, -3.0)]
    );
}

#[test]
fn map_pins_car_marker_kind_is_distinct() {
    assert_ne!(MapMarkerKind::Car, MapMarkerKind::Death);
    assert_ne!(MapMarkerKind::Car, MapMarkerKind::Waypoint);
}

#[test]
fn map_pins_drowned_position() {
    let drowned_at = Vec3::new(200.0, -4.0, -75.0);
    assert_eq!(MapState::death_xz(drowned_at), Vec2::new(200.0, -75.0));

    let mut state = MapState::new();
    state.note_death(MapState::death_xz(drowned_at));
    assert_eq!(count_kind(&state, MapMarkerKind::Death), vec![Vec2::new(200.0, -75.0)]);
}
