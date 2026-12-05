//! Tests for map pins of accepted jobs (R60-04). Pure logic in `game_camp::map::job_pins`.

use game::bounties::{BountyDef, CLEAR_POI};
use game::map::{
    collect_markers, job_pin_markers, JobPinSources, MapBuilding, MapMarkerKind, MapState,
};
use glam::{Vec2, Vec3};

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

fn empty_sources<'a>() -> JobPinSources<'a> {
    JobPinSources {
        player_xz: Vec2::ZERO,
        explore_places: &[],
        explore_names: &[],
        clear_building_types: &[],
        found: &[],
        distress_spots: &[],
    }
}

#[test]
fn job_pin_explore_uses_town_position() {
    let places = vec![("Millbrook".to_string(), Vec3::new(120.0, 9.0, -340.0))];
    let explore = names(&["Millbrook"]);
    let src = JobPinSources {
        explore_places: &places,
        explore_names: &explore,
        ..empty_sources()
    };
    let (pins, notices) = job_pin_markers(&src);
    assert!(notices.is_empty());
    assert_eq!(pins.len(), 1);
    assert_eq!(pins[0].kind, MapMarkerKind::Job);
    assert_eq!(pins[0].position, Vec2::new(120.0, -340.0));
}

#[test]
fn job_pin_explore_unknown_place_gives_notice_not_pin() {
    let explore = names(&["Nowhere"]);
    let src = JobPinSources {
        explore_names: &explore,
        ..empty_sources()
    };
    let (pins, notices) = job_pin_markers(&src);
    assert!(pins.is_empty());
    assert_eq!(notices, vec!["Place Nowhere is not on the map".to_string()]);
}

#[test]
fn job_pin_clear_picks_nearest_known_building_of_type() {
    let found = vec![
        MapBuilding::new("a", "house_small", Vec2::new(300.0, 0.0), false),
        MapBuilding::new("b", "house_small", Vec2::new(40.0, 30.0), false),
    ];
    let clear = names(&["house_small"]);
    let src = JobPinSources {
        player_xz: Vec2::new(0.0, 0.0),
        clear_building_types: &clear,
        found: &found,
        ..empty_sources()
    };
    let (pins, notices) = job_pin_markers(&src);
    assert!(notices.is_empty());
    assert_eq!(pins.len(), 1);
    assert_eq!(pins[0].kind, MapMarkerKind::Job);
    assert_eq!(pins[0].position, Vec2::new(40.0, 30.0));
}

#[test]
fn job_pin_clear_with_none_known_gives_notice_and_no_pin() {
    let clear = names(&["gas_station"]);
    let found = vec![MapBuilding::new("a", "shop", Vec2::new(5.0, 5.0), false)];
    let src = JobPinSources {
        clear_building_types: &clear,
        found: &found,
        ..empty_sources()
    };
    let (pins, notices) = job_pin_markers(&src);
    assert!(pins.is_empty());
    assert_eq!(notices, vec!["No known gas station on the map yet".to_string()]);
}

#[test]
fn job_map_notice_uses_readable_building_name() {
    let clear = names(&["house_small"]);
    let src = JobPinSources {
        clear_building_types: &clear,
        ..empty_sources()
    };
    let (pins, notices) = job_pin_markers(&src);
    assert!(pins.is_empty());
    assert_eq!(notices, vec!["No known house on the map yet".to_string()]);
}

#[test]
fn job_pin_clear_ignores_other_building_types() {
    let clear = names(&["shop"]);
    let found = vec![
        MapBuilding::new("a", "house_small", Vec2::new(1.0, 1.0), false),
        MapBuilding::new("b", "shop", Vec2::new(90.0, 90.0), true),
    ];
    let src = JobPinSources {
        clear_building_types: &clear,
        found: &found,
        ..empty_sources()
    };
    let (pins, _) = job_pin_markers(&src);
    assert_eq!(pins.len(), 1);
    assert_eq!(pins[0].position, Vec2::new(90.0, 90.0));
}

#[test]
fn job_pin_distress_pins_each_spot_at_xz() {
    let spots = [[10.0, 3.0, -20.0], [-5.0, 99.0, 7.5]];
    let src = JobPinSources {
        distress_spots: &spots,
        ..empty_sources()
    };
    let (pins, notices) = job_pin_markers(&src);
    assert!(notices.is_empty());
    let positions: Vec<Vec2> = pins.iter().map(|p| p.position).collect();
    assert_eq!(positions, vec![Vec2::new(10.0, -20.0), Vec2::new(-5.0, 7.5)]);
    assert!(pins.iter().all(|p| p.kind == MapMarkerKind::Job));
}

#[test]
fn job_pin_kind_is_job() {
    assert_ne!(MapMarkerKind::Job, MapMarkerKind::Bounty);
    assert_ne!(MapMarkerKind::Job, MapMarkerKind::Building);
}

#[test]
fn job_pin_bounty_kind_unchanged() {
    let bounty = BountyDef {
        id: "bounty_clear".into(),
        bounty_type: CLEAR_POI.into(),
        target: 1,
        target_x: 12.0,
        target_z: -8.0,
        ..Default::default()
    };
    let markers = collect_markers(&MapState::new(), std::iter::empty(), &[bounty]);
    assert_eq!(markers.len(), 1);
    assert_eq!(markers[0].kind, MapMarkerKind::Bounty);
    assert_eq!(markers[0].position, Vec2::new(12.0, -8.0));
}

#[test]
fn job_pin_no_sources_no_pins() {
    let (pins, notices) = job_pin_markers(&empty_sources());
    assert!(pins.is_empty());
    assert!(notices.is_empty());
}

#[test]
fn job_fix_explore_pin_uses_the_nearest_place_of_that_name() {
    let names = vec!["the lake".to_string()];
    let places = vec![
        ("the lake".to_string(), Vec3::new(-1000.0, 0.0, 0.0)),
        ("the lake".to_string(), Vec3::new(200.0, 0.0, -50.0)),
    ];
    let src = JobPinSources {
        player_xz: Vec2::new(300.0, -40.0),
        explore_places: &places,
        explore_names: &names,
        clear_building_types: &[],
        found: &[],
        distress_spots: &[],
    };
    let (pins, notices) = job_pin_markers(&src);
    assert!(notices.is_empty());
    assert_eq!(pins.len(), 1);
    assert_eq!(pins[0].position, Vec2::new(200.0, -50.0));
}
