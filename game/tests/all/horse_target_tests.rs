//! Tests for the zombie-vs-horse target rule and the horse hit rate (R53 danger).

use game_zombie::horse_target::{in_hit_reach, horse_hit_per_second, pick_target, TargetConfig, ZombieTarget};

fn cfg() -> TargetConfig {
    TargetConfig::default()
}

#[test]
fn horse_near_zombie_and_far_player_is_target() {
    let c = cfg();
    let t = pick_target([0.0, 0.0], [10.0, 0.0], [50.0, 0.0], false, &c);
    assert_eq!(t, ZombieTarget::Horse);
}

#[test]
fn horse_beyond_aggro_range_is_ignored() {
    let c = cfg();
    let t = pick_target([0.0, 0.0], [16.0, 0.0], [50.0, 0.0], false, &c);
    assert_eq!(t, ZombieTarget::Player);
}

#[test]
fn player_nearer_than_horse_is_target() {
    let c = cfg();
    // Horse 5 m from the zombie, player 4 m from the zombie.
    let t = pick_target([0.0, 0.0], [5.0, 0.0], [0.0, 4.0], false, &c);
    assert_eq!(t, ZombieTarget::Player);
}

#[test]
fn horse_in_camp_is_never_target() {
    let c = cfg();
    let t = pick_target([0.0, 0.0], [3.0, 0.0], [50.0, 0.0], true, &c);
    assert_eq!(t, ZombieTarget::Player);
}

#[test]
fn aggro_range_is_inclusive_at_15_metres() {
    let c = cfg();
    assert_eq!(pick_target([0.0, 0.0], [15.0, 0.0], [50.0, 0.0], false, &c), ZombieTarget::Horse);
    assert_eq!(pick_target([0.0, 0.0], [15.01, 0.0], [50.0, 0.0], false, &c), ZombieTarget::Player);
}

#[test]
fn hit_reach_is_inclusive_at_2_metres() {
    let c = cfg();
    assert!(in_hit_reach([0.0, 0.0], [2.0, 0.0], &c));
    assert!(!in_hit_reach([0.0, 0.0], [2.01, 0.0], &c));
}

#[test]
fn hit_per_second_uses_damage_over_cooldown() {
    assert_eq!(horse_hit_per_second(20.0, 1.0, 0.5), 20.0);
}

#[test]
fn hit_per_second_clamps_cooldown_to_minimum() {
    // 0.1 s cooldown is clamped to 0.5 s: 20 / 0.5 = 40.
    assert_eq!(horse_hit_per_second(20.0, 0.1, 0.5), 40.0);
}

#[test]
fn hit_per_second_is_zero_for_negative_damage() {
    assert_eq!(horse_hit_per_second(-5.0, 1.0, 0.5), 0.0);
}

#[test]
fn config_loads_from_repo_file() {
    let c = TargetConfig::from_repo().expect("data/horse_targeting.json should load");
    assert_eq!(c.aggro_range_m, 15.0);
    assert_eq!(c.hit_range_m, 2.0);
    assert!(c.wild_horses_ignored);
}

#[test]
fn every_zombie_type_hits_a_horse_for_positive_rate() {
    let text = std::fs::read_to_string(paths::repo_path("data/zombies.json")).expect("data/zombies.json");
    let json: serde_json::Value = serde_json::from_str(&text).expect("zombies.json parses");
    let types = json["types"].as_object().expect("types object");
    assert!(!types.is_empty());
    let min = TargetConfig::from_repo().expect("horse_targeting.json").min_attack_cooldown_sec;
    for (name, def) in types {
        let dmg = def["attackDamage"].as_f64().expect("attackDamage") as f32;
        let cd = def["attackCooldown"].as_f64().expect("attackCooldown") as f32;
        assert!(horse_hit_per_second(dmg, cd, min) > 0.0, "{name} must hurt a horse");
    }
}
