//! Night stalker: data rows, movement rule and the night-only spawn cap (R61-05).

use game::spawner::SpawnConfig;
use game::zombie::stalker::STALKER_ID;
use game::zombie::{is_stalker, may_spawn, stalker_step, StalkerConfig, ZombieDefs};
use glam::Vec2;

fn load_stalker_cfg() -> StalkerConfig {
    let text = std::fs::read_to_string(paths::repo_path("data/stalker.json"))
        .expect("data/stalker.json should read");
    StalkerConfig::from_json(&text).expect("data/stalker.json should load")
}

/// Stalker-to-player vector for a player standing at -Z of the stalker, so the stalker is at +Z.
const TO_PLAYER: Vec2 = Vec2::new(0.0, -20.0);
/// Player facing +Z: looking straight at the stalker.
const LOOKING_AT: Vec2 = Vec2::new(0.0, 1.0);
/// Player facing -Z: looking away from the stalker.
const LOOKING_AWAY: Vec2 = Vec2::new(0.0, -1.0);

#[test]
fn stalker_json_zombie_row_loads_as_zombie_def() {
    let defs = ZombieDefs::load_default().expect("data/zombies.json should load");
    let def = defs.get(STALKER_ID).expect("zombies.json has a stalker type");
    assert_eq!(def.models, vec!["zombie_stalker".to_string()]);
    assert_eq!(def.max_health, 60.0);
    assert_eq!(def.chase_speed, 6.5);
    assert_eq!(def.sight_range, 30.0);
    assert_eq!(def.sight_fov_deg, 100.0);
    assert_eq!(def.hearing_multiplier, 0.4);
    assert_eq!(def.attack_range, 1.6);
    assert_eq!(def.attack_damage, 30.0);
    assert_eq!(def.attack_windup, 0.5);
    assert_eq!(def.attack_cooldown, 1.5);
    assert_eq!(def.lose_target_time, 8.0);
    assert_eq!(def.xp, 40.0);
    assert_eq!(def.color, "#2a2f3a");
    assert!(def.run_clip.is_none());
}

#[test]
fn stalker_json_special_block_loads() {
    let cfg = load_stalker_cfg();
    assert_eq!(cfg.sneak_speed, 1.6);
    assert_eq!(cfg.rush_speed, 6.5);
    assert_eq!(cfg.rush_range, 12.0);
    assert_eq!(cfg.seen_cone_deg, 55.0);
    assert_eq!(cfg.max_alive, 1);
}

#[test]
fn stalker_validate_rejects_zero_speed_and_bad_cone() {
    let base = load_stalker_cfg();
    assert!(base.validate().is_ok());

    let mut zero_speed = base.clone();
    zero_speed.sneak_speed = 0.0;
    assert!(zero_speed.validate().is_err());

    let mut bad_cone = base.clone();
    bad_cone.seen_cone_deg = 200.0;
    assert!(bad_cone.validate().is_err());

    let mut no_cap = base;
    no_cap.max_alive = 0;
    assert!(no_cap.validate().is_err());
}

#[test]
fn stalker_is_only_the_stalker_id() {
    assert!(is_stalker("stalker"));
    assert!(!is_stalker("walker"));
    assert!(!is_stalker("screamer"));
    assert!(!is_stalker("Stalker"));
}

#[test]
fn stalker_step_rushes_when_close_even_if_seen() {
    let cfg = load_stalker_cfg();
    let step = stalker_step(&cfg, Vec2::new(0.0, -5.0), LOOKING_AT, 5.0);
    assert!(step.rush);
    assert_eq!(step.speed, 6.5);
}

#[test]
fn stalker_step_freezes_when_seen_far_away() {
    let cfg = load_stalker_cfg();
    let step = stalker_step(&cfg, TO_PLAYER, LOOKING_AT, 20.0);
    assert!(!step.rush);
    assert_eq!(step.speed, 0.0);
}

#[test]
fn stalker_step_creeps_when_not_seen() {
    let cfg = load_stalker_cfg();
    let step = stalker_step(&cfg, TO_PLAYER, LOOKING_AWAY, 20.0);
    assert!(!step.rush);
    assert_eq!(step.speed, 1.6);
}

#[test]
fn stalker_step_from_behind_creeps_up() {
    let cfg = load_stalker_cfg();
    // Stalker behind the player: the player faces away, so the stalker is not seen.
    let behind_to_player = Vec2::new(0.0, 20.0);
    let player_facing_away = Vec2::new(0.0, 1.0);
    let step = stalker_step(&cfg, behind_to_player, player_facing_away, 20.0);
    assert!(!step.rush);
    assert_eq!(step.speed, 1.6);
}

#[test]
fn stalker_step_zero_vectors_do_not_give_nan() {
    let cfg = load_stalker_cfg();
    let step = stalker_step(&cfg, Vec2::ZERO, Vec2::ZERO, 20.0);
    assert!(step.speed.is_finite());
    assert_eq!(step.speed, 1.6);
    let step = stalker_step(&cfg, TO_PLAYER, Vec2::ZERO, 20.0);
    assert!(step.speed.is_finite());
    assert_eq!(step.speed, 1.6);
}

#[test]
fn stalker_may_spawn_needs_night_and_room() {
    assert!(may_spawn(0, 1, true));
    assert!(!may_spawn(1, 1, true));
    assert!(!may_spawn(0, 1, false));
    assert!(may_spawn(0, 2, true));
}

#[test]
fn stalker_night_table_has_it_and_day_table_does_not() {
    let cfg = SpawnConfig::load_default().expect("data/spawning.json should load");
    let night = cfg
        .types
        .night
        .iter()
        .find(|e| e.id == STALKER_ID)
        .expect("night table has stalker");
    assert_eq!(night.weight, 0.03);
    assert!(cfg.types.day.iter().all(|e| e.id != STALKER_ID));
}
