//! Tests for radio tower placement, the reveal radius and the `towers` save.

use glam::Vec2;

use super::TowerConfigData;
use super::place::place_towers;
use super::state::{Towers, reveal_tower_fog};
use crate::map::MapExplore;

fn cfg() -> TowerConfigData {
    TowerConfigData {
        count: 4,
        search_radius_m: 400.0,
        search_step_m: 50.0,
        hill_probe_m: 20.0,
        min_spacing_m: 60.0,
        reveal_radius_m: 120.0,
        climb_seconds: 2.0,
        interact_range_m: 5.0,
        top_height_m: 24.5,
        platform_half_m: 1.6,
        leg_half_m: 2.2,
        leg_height_m: 4.0,
        model: "radio_tower".to_string(),
        marker_label: "Radio Tower".to_string(),
        marker_color: "yellow".to_string(),
    }
}

/// One hill at `at`, flat ground elsewhere.
fn hill_height(at: Vec2) -> impl Fn(f32, f32) -> f32 {
    move |x, z| {
        let d = Vec2::new(x, z).distance(at);
        (70.0 - d * 0.3).max(4.0)
    }
}

#[test]
fn towers_placement_prefers_the_hill() {
    let hill = Vec2::new(150.0, -100.0);
    let spots = place_towers(7, &cfg(), hill_height(hill), |_| false);
    assert_eq!(spots.len(), 4);
    assert!(
        spots[0].position.distance(hill) < 60.0,
        "the first tower stands on the hill, got {:?}",
        spots[0].position
    );
    assert_eq!(spots[0].id, "tower_0");
}

#[test]
fn towers_placement_is_seeded() {
    let hill = Vec2::new(0.0, 0.0);
    let a = place_towers(7, &cfg(), hill_height(hill), |_| false);
    let b = place_towers(7, &cfg(), hill_height(hill), |_| false);
    assert_eq!(a, b);
    assert_eq!(
        a.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        vec!["tower_0", "tower_1", "tower_2", "tower_3"]
    );
}

#[test]
fn towers_placement_skips_blocked_points() {
    let hill = Vec2::new(150.0, -100.0);
    let blocked = move |p: Vec2| p.distance(hill) < 120.0;
    let spots = place_towers(7, &cfg(), hill_height(hill), blocked);
    assert!(!spots.is_empty());
    for spot in &spots {
        assert!(
            !blocked(spot.position),
            "a tower was put in a blocked spot: {:?}",
            spot.position
        );
    }
}

#[test]
fn towers_placement_keeps_spacing() {
    let hill = Vec2::new(150.0, -100.0);
    let spots = place_towers(7, &cfg(), hill_height(hill), |_| false);
    for (i, a) in spots.iter().enumerate() {
        for b in &spots[i + 1..] {
            assert!(
                a.position.distance(b.position) >= 60.0,
                "towers {:?} and {:?} are too close",
                a.position,
                b.position
            );
        }
    }
}

#[test]
fn towers_reveal_radius_reveals_near_and_not_far() {
    let mut map = MapExplore::new();
    let centre = Vec2::new(100.0, 100.0);
    let added = reveal_tower_fog(&mut map, centre, 120.0);
    assert!(added > 0);
    assert!(map.is_revealed(MapExplore::cell_of(centre)));
    assert!(map.is_revealed(MapExplore::cell_of(centre + Vec2::new(100.0, 0.0))));
    assert!(!map.is_revealed(MapExplore::cell_of(centre + Vec2::new(0.0, 160.0))));
    assert!(!map.is_revealed(MapExplore::cell_of(centre + Vec2::new(400.0, 0.0))));
    assert_eq!(
        reveal_tower_fog(&mut map, centre, 120.0),
        0,
        "revealing again adds nothing"
    );
}

#[test]
fn towers_climb_marks_once_and_saves() {
    let spots = vec![super::place::TowerSpot {
        id: "tower_0".to_string(),
        position: Vec2::new(10.0, 20.0),
    }];
    let mut towers = Towers::new(&spots);
    assert!(towers.climb(0));
    assert!(!towers.climb(0), "a tower counts once");
    assert_eq!(towers.take_pending(), vec![Vec2::new(10.0, 20.0)]);
    assert!(towers.take_pending().is_empty());
    assert_eq!(towers.climbed_count(), 1);

    let saved = towers.to_save();
    let mut fresh = Towers::new(&spots);
    fresh.load_save(&saved);
    assert!(fresh.is_climbed(0));
    assert!(
        fresh.take_pending().is_empty(),
        "a loaded climb is not shown again"
    );
}
