//! R53-02: pure horse health rules (hit, badly hurt, throw, flee, death, heal, save round trip).

use game::horses::danger::{
    DangerConfig, HorseEvent, HorseHealth, HorseMood, get_up_seconds, throw_damage,
};

fn cfg() -> DangerConfig {
    DangerConfig::default()
}

fn full() -> HorseHealth {
    HorseHealth::new(&cfg())
}

#[test]
fn horse_danger_config_loads_from_repo() {
    let c = DangerConfig::from_repo().expect("data/horse_danger.json loads");
    assert_eq!(c.badly_hurt_below, 30.0);
    assert_eq!(c.flee_seconds, 6.0, "fleeSeconds comes from data/horse.json");
    assert_eq!(c.max_health, 100.0, "maxHealth comes from data/horse.json");
    assert_eq!(c.bandage_item, "bandage");
}

#[test]
fn horse_danger_small_hit_stays_calm() {
    let c = cfg();
    let mut h = full();
    let ev = h.take_hit(60.0, true, &c);
    assert_eq!(h.hp, 40.0);
    assert!((h.hp_fraction() - 0.4).abs() < 1e-6);
    assert!(!h.is_fleeing() && !h.is_dead());
    assert_eq!(ev, vec![HorseEvent::Hit]);
    assert_eq!(h.mood, HorseMood::Calm);
    assert_eq!(h.hurt_clip_cd, c.hurt_clip_cooldown_sec);
}

#[test]
fn horse_danger_badly_hurt_ridden_throws_and_flees() {
    let c = cfg();
    let mut h = full();
    let ev = h.take_hit(80.0, true, &c);
    assert_eq!(h.hp, 20.0);
    assert_eq!(
        ev,
        vec![HorseEvent::Hit, HorseEvent::BadlyHurt, HorseEvent::Thrown, HorseEvent::FleeStart]
    );
    assert_eq!(h.mood, HorseMood::Fleeing);
}

#[test]
fn horse_danger_badly_hurt_unridden_does_not_throw() {
    let c = cfg();
    let mut h = full();
    let ev = h.take_hit(80.0, false, &c);
    assert!(!ev.contains(&HorseEvent::Thrown));
    assert!(ev.contains(&HorseEvent::FleeStart));
    assert_eq!(h.mood, HorseMood::Fleeing);
}

#[test]
fn horse_danger_hit_to_zero_dies_and_body_goes_later() {
    let c = cfg();
    let mut h = full();
    let ev = h.take_hit(100.0, true, &c);
    assert_eq!(ev, vec![HorseEvent::Hit, HorseEvent::Died]);
    assert_eq!(h.mood, HorseMood::Dead);
    assert_eq!(h.body_s, c.dead_body_seconds);
    assert_eq!(h.body_s, 60.0);
    assert_eq!(h.tick(61.0, false, &c), vec![HorseEvent::BodyGone]);
    assert!(h.tick(1.0, false, &c).is_empty(), "BodyGone is emitted once");
    assert_eq!(h.mood, HorseMood::Dead, "a dead horse never comes back");
}

#[test]
fn horse_danger_dead_horse_ignores_hits_and_heals() {
    let c = cfg();
    let mut h = full();
    h.take_hit(100.0, false, &c);
    assert!(h.take_hit(50.0, true, &c).is_empty());
    assert!(h.heal_feed(&c).is_empty());
    assert!(h.heal_bandage(&c).is_empty());
    assert_eq!(h.hp, 0.0);
    assert_eq!(h.mood, HorseMood::Dead);
}

#[test]
fn horse_danger_flee_waits_for_zombies_to_clear() {
    let c = cfg();
    let mut h = full();
    h.take_hit(80.0, false, &c);
    // 6 s with a zombie within 40 m: still fleeing, no end event.
    for _ in 0..12 {
        assert!(h.tick(0.5, true, &c).is_empty());
    }
    assert!(h.is_fleeing(), "a zombie within 40 m keeps the flee going");
    assert!(h.flee_s >= c.flee_seconds);
    // Zombie gone: the flee ends and the horse is calm again.
    assert_eq!(h.tick(0.1, false, &c), vec![HorseEvent::FleeEnd]);
    assert_eq!(h.mood, HorseMood::Calm);
    assert_eq!(h.flee_s, 0.0);
}

#[test]
fn horse_danger_flee_needs_minimum_time_even_with_no_zombies() {
    let c = cfg();
    let mut h = full();
    h.take_hit(80.0, false, &c);
    assert!(h.tick(5.0, false, &c).is_empty(), "5 s is under fleeSeconds 6");
    assert_eq!(h.tick(1.5, false, &c), vec![HorseEvent::FleeEnd]);
}

#[test]
fn horse_danger_feed_heals_a_little() {
    let c = cfg();
    let mut h = full();
    h.take_hit(75.0, false, &c);
    assert_eq!(h.hp, 25.0);
    assert_eq!(h.heal_feed(&c), vec![HorseEvent::FedHeal]);
    assert_eq!(h.hp, 35.0);
}

#[test]
fn horse_danger_bandage_heals_capped_at_max() {
    let c = cfg();
    let mut h = full();
    h.take_hit(5.0, false, &c);
    assert_eq!(h.heal_bandage(&c), vec![HorseEvent::BandageHeal]);
    assert_eq!(h.hp, 100.0);
}

#[test]
fn horse_danger_healing_does_not_stop_flee() {
    let c = cfg();
    let mut h = full();
    h.take_hit(80.0, false, &c);
    assert_eq!(h.hp, 20.0);
    h.heal_feed(&c);
    assert_eq!(h.hp, 30.0);
    assert_eq!(h.mood, HorseMood::Fleeing);
}

#[test]
fn horse_danger_saved_round_trip_keeps_hp_mood_and_flee() {
    let c = cfg();
    let mut h = full();
    h.take_hit(80.0, false, &c);
    h.tick(2.0, false, &c);
    let (hp, dead, flee_s) = h.to_saved();
    let back = HorseHealth::from_saved(hp, dead, flee_s, &c);
    assert_eq!(back.hp, 20.0);
    assert_eq!(back.mood, HorseMood::Fleeing);
    assert_eq!(back.flee_s, 2.0);
}

#[test]
fn horse_danger_saved_dead_horse_stays_dead_with_no_body_timer() {
    let c = cfg();
    let mut back = HorseHealth::from_saved(0.0, true, 0.0, &c);
    assert!(back.is_dead());
    assert_eq!(back.body_s, 0.0);
    assert!(back.tick(100.0, false, &c).is_empty(), "the body is already gone after a load");
}

#[test]
fn horse_danger_throw_and_get_up_numbers() {
    let c = cfg();
    assert_eq!(throw_damage(&c), 10.0);
    assert_eq!(get_up_seconds(&c), 1.0);
}

#[test]
fn horse_danger_hurt_clip_cooldown_counts_down() {
    let c = cfg();
    let mut h = full();
    h.take_hit(5.0, false, &c);
    assert_eq!(h.hurt_clip_cd, 1.0);
    h.tick(0.5, false, &c);
    assert_eq!(h.hurt_clip_cd, 0.5);
    h.tick(1.0, false, &c);
    assert_eq!(h.hurt_clip_cd, 0.0);
}
