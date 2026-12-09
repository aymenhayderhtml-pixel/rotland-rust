//! Unit tests for the plague nest rules.

use glam::Vec2;

use super::config::NestConfigData;
use super::place::{place_nests, NestAnchor};
use super::state::{wave_offsets, Nests};

fn cfg() -> NestConfigData {
    NestConfigData::from_repo().expect("data/nests.json loads")
}

fn town(id: &str, x: f32, z: f32) -> NestAnchor {
    NestAnchor { id: id.to_string(), center: Vec2::new(x, z), radius: 180.0 }
}

#[test]
fn nests_json_loads_and_has_numbers() {
    let c = cfg();
    assert!(c.max_hp > 0.0);
    assert!(c.wave_bands > 0);
    assert!(c.spawn_every_s > 0.0);
    assert!(!c.loot.is_empty());
    assert!(!c.model.is_empty());
}

#[test]
fn bad_nest_numbers_are_rejected() {
    let mut c = cfg();
    c.max_hp = 0.0;
    assert!(c.validate().is_err());
    let mut c = cfg();
    c.wave_bands = 0;
    assert!(c.validate().is_err());
    let mut c = cfg();
    c.city_radius_fraction = 2.0;
    assert!(c.validate().is_err());
}

#[test]
fn placement_is_seeded_and_counts_match() {
    let c = cfg();
    let towns = [town("dusthollow", 0.0, 0.0), town("blackwater", 900.0, 0.0)];
    let city = NestAnchor { id: "city".into(), center: Vec2::new(450.0, 600.0), radius: 200.0 };
    let a = place_nests(7, &towns, Some(&city), &c);
    let b = place_nests(7, &towns, Some(&city), &c);
    assert_eq!(a, b, "the same seed gives the same nests");
    let expected = (towns.len() as u32 * c.per_town + c.per_city) as usize;
    assert_eq!(a.len(), expected);
    let other = place_nests(8, &towns, Some(&city), &c);
    assert_ne!(a, other, "another seed moves the nests");
    // ids are unique
    for (i, s) in a.iter().enumerate() {
        assert!(a.iter().skip(i + 1).all(|o| o.id != s.id));
    }
}

#[test]
fn nests_stay_inside_their_place_and_keep_spacing() {
    let mut c = cfg();
    c.per_town = 2;
    c.per_city = 0;
    let towns = [NestAnchor { id: "dusthollow".into(), center: Vec2::ZERO, radius: 500.0 }];
    let spots = place_nests(3, &towns, None, &c);
    assert_eq!(spots.len(), 2);
    for s in &spots {
        assert!(s.position.distance(towns[0].center) <= towns[0].radius + 0.01);
        assert_eq!(s.town, "dusthollow");
    }
    assert!(spots[0].position.distance(spots[1].position) >= c.min_spacing_m - 0.01);
}

#[test]
fn city_nests_blame_the_nearest_town() {
    let c = cfg();
    let towns = [town("far", 0.0, 0.0), town("near", 2000.0, 0.0)];
    let city = NestAnchor { id: "city".into(), center: Vec2::new(1950.0, 0.0), radius: 100.0 };
    let spots = place_nests(5, &towns, Some(&city), &c);
    let city_spots: Vec<_> = spots.iter().filter(|s| s.id.starts_with("nest_city")).collect();
    assert_eq!(city_spots.len(), c.per_city as usize);
    assert!(city_spots.iter().all(|s| s.town == "near"));
}

#[test]
fn hits_pass_bands_and_destroy() {
    let c = cfg();
    let spots = place_nests(1, &[town("t", 0.0, 0.0)], None, &c);
    let mut nests = Nests::new(&spots, &c);
    assert_eq!(nests.alive(), 1);
    // one quarter of the HP: the first band starts one wave
    let hit = nests.hit(0, c.max_hp / 4.0 + 0.1, &c).expect("hit lands");
    assert_eq!(hit.wave, c.wave_zombies);
    assert!(!hit.destroyed);
    // small hit in the same band: no new wave
    let hit = nests.hit(0, 1.0, &c).expect("hit lands");
    assert_eq!(hit.wave, 0);
    // killing blow: destroyed, loot ready, another wave
    let hit = nests.hit(0, c.max_hp, &c).expect("hit lands");
    assert!(hit.destroyed);
    assert!(hit.wave >= c.wave_zombies);
    assert_eq!(nests.alive(), 0);
    assert!(nests.hit(0, 10.0, &c).is_none(), "a dead nest takes no more hits");
    let rewards = nests.take_rewards();
    assert_eq!(rewards.len(), 1);
    assert_eq!(rewards[0].loot.len(), c.loot.len());
    assert!(nests.take_rewards().is_empty(), "rewards are handed out once");
}

#[test]
fn a_hit_with_no_damage_does_nothing() {
    let c = cfg();
    let spots = place_nests(1, &[town("t", 0.0, 0.0)], None, &c);
    let mut nests = Nests::new(&spots, &c);
    assert!(nests.hit(0, 0.0, &c).is_none());
    assert!(nests.hit(0, f32::NAN, &c).is_none());
    assert!(nests.hit(9, 10.0, &c).is_none());
}

#[test]
fn town_pressure_is_added_once_per_day_and_stops_when_destroyed() {
    let c = cfg();
    let spots = place_nests(1, &[town("t", 0.0, 0.0)], None, &c);
    let mut nests = Nests::new(&spots, &c);
    let day1 = nests.daily_pressure(1, &c);
    assert_eq!(day1.len(), 1);
    assert_eq!(day1[0].0, "t");
    assert!(nests.daily_pressure(1, &c).is_empty(), "same day again does nothing");
    let _ = nests.hit(0, c.max_hp * 2.0, &c);
    assert!(nests.daily_pressure(2, &c).is_empty(), "a destroyed nest adds no threat");
}

#[test]
fn seen_marker_comes_once_when_close() {
    let c = cfg();
    let spots = place_nests(1, &[town("t", 0.0, 0.0)], None, &c);
    let mut nests = Nests::new(&spots, &c);
    let far = Vec2::splat(10_000.0);
    assert!(nests.mark_seen(far, &c).is_empty());
    let near = spots[0].position;
    assert_eq!(nests.mark_seen(near, &c).len(), 1);
    assert!(nests.mark_seen(near, &c).is_empty(), "marked only once");
}

#[test]
fn save_round_trip_keeps_hp_dead_and_seen() {
    let c = cfg();
    let spots = place_nests(1, &[town("t", 0.0, 0.0)], None, &c);
    let mut nests = Nests::new(&spots, &c);
    nests.mark_seen(spots[0].position, &c);
    let _ = nests.hit(0, 12.0, &c);
    let saved = nests.to_save();
    let mut back = Nests::new(&spots, &c);
    back.load_save(&saved, &c);
    assert_eq!(back.list[0].hp, nests.list[0].hp);
    assert!(back.list[0].seen);
    assert!(!back.list[0].destroyed);
    // a destroyed nest stays dead
    nests.hit(0, c.max_hp * 2.0, &c);
    let mut back = Nests::new(&spots, &c);
    back.load_save(&nests.to_save(), &c);
    assert!(back.list[0].destroyed);
    assert_eq!(back.alive(), 0);
    // junk is ignored
    let mut back = Nests::new(&spots, &c);
    back.load_save(&serde_json::json!({ "nests": [ { "id": "nope" }, 5 ] }), &c);
    assert_eq!(back.list[0].hp, c.max_hp);
}

#[test]
fn wave_offsets_form_a_ring() {
    let offs = wave_offsets(6, 5.0);
    assert_eq!(offs.len(), 6);
    for o in &offs {
        assert!((o.length() - 5.0).abs() < 1e-4);
    }
    assert!(wave_offsets(0, 5.0).is_empty());
}
