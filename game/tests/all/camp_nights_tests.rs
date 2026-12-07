//! Pure tests for camp nights (`game_camp/src/camp_nights/`).

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use glam::Vec3;
use game::camp_nights::{
    away_siege_damage, event_is_danger, event_message, first_siege_day, guard_anchor_point,
    hours_until_siege, inside_ring, is_night_hour, night_day, repair_take, ring_distance,
    to_local, to_world, wall_attack_spot, CampNightEvent, CampNightInput, CampNights,
    CampNightsConfig, CampNightsSave, CampNightsTestMode, NightKind, NightZombie,
};

pub(crate) fn base_input<'a>(
    day: i32,
    hour: f32,
    player: Vec3,
    walls_level: u8,
    wall_hp: f32,
    wall_hp_max: f32,
    zombies: &'a [NightZombie<'a>],
) -> CampNightInput<'a> {
    CampNightInput {
        dt: 1.0,
        day,
        hour,
        camp_center: Vec3::ZERO,
        camp_yaw: 0.0,
        wall_radius: 20.0,
        player,
        walls_level,
        wall_hp,
        wall_hp_max,
        zombies,
    }
}

#[test]
fn camp_nights_config_loads_data_and_defaults() {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    assert_eq!(cfg.siege_every_nights, 5);
    assert_eq!(cfg.warning_hours, 24.0);
    assert_eq!(cfg.attack_delay_sec, 30.0);
    assert_eq!(cfg.probe_size, 6);
    assert_eq!(cfg.siege_size, 20);
    assert_eq!(cfg.siege_brutes, 2);
    assert_eq!(cfg.spawn_dist_m, 60.0);
    assert_eq!(cfg.near_camp_m, 150.0);
    assert_eq!(cfg.wall_reach_m, 3.0);
    assert_eq!(cfg.attack_spot_out_m, 1.2);
    assert_eq!(cfg.max_wall_attackers, 24);
    assert_eq!(cfg.wall_dps_for("walker"), 1.0);
    assert_eq!(cfg.wall_dps_for("brute"), 8.0);
    assert_eq!(cfg.wall_dps_for("unknown_kind"), 0.8);
    assert_eq!(cfg.away_siege_wall_damage_frac, 0.5);
    assert_eq!(cfg.guard_post_inset_m, 3.0);
    assert_eq!(cfg.repair_per_press, 5);
    assert_eq!(cfg.repair_reach_m, 3.0);
    assert_eq!(cfg.repair_order, vec!["wood", "scrap_metal"]);
    assert_eq!(cfg.damaged_below_frac, 0.5);
    assert_eq!(
        cfg.test_mode,
        CampNightsTestMode {
            attack_delay_sec: 3.0,
            spawn_dist_m: 30.0,
            wall_damage_mult: 10.0,
            probe_wall_damage_mult: 1.0,
        }
    );

    let empty = CampNightsConfig::from_json("{}").expect("{} must load defaults");
    assert_eq!(empty, cfg);
}

#[test]
fn camp_nights_calendar_rules() {
    assert!(!is_night_hour(12.0));
    assert!(is_night_hour(20.0));
    assert!(is_night_hour(2.0));
    assert_eq!(night_day(3, 21.0), 3);
    assert_eq!(night_day(4, 2.0), 3);
    assert_eq!(night_day(3, 12.0), 3);

    assert_eq!(first_siege_day(1, 5), 5);
    assert_eq!(first_siege_day(5, 5), 5);
    assert_eq!(first_siege_day(6, 5), 10);
    assert_eq!(first_siege_day(23, 5), 25);

    assert!((hours_until_siege(4, 20.0, 5) - 24.0).abs() < 1e-4);
    assert!((hours_until_siege(5, 12.0, 5) - 8.0).abs() < 1e-4);
}

#[test]
fn camp_nights_ring_and_spots_math() {
    let center = Vec3::new(10.0, 0.0, -5.0);
    for yaw in [0.0_f32, FRAC_PI_2] {
        let outside_north = to_world(center, yaw, 0.0, -21.2);
        assert!(!inside_ring(center, yaw, 20.0, outside_north));
        assert!((ring_distance(center, yaw, 20.0, outside_north) - 1.2).abs() < 1e-4);

        let local_back = to_local(center, yaw, outside_north);
        assert!(local_back.x.abs() < 1e-4);
        assert!((local_back.y + 21.2).abs() < 1e-4);

        let inside = to_world(center, yaw, 5.0, -17.0);
        assert!(inside_ring(center, yaw, 20.0, inside));
        assert!((ring_distance(center, yaw, 20.0, inside) - 3.0).abs() < 1e-4);
    }

    let spot = wall_attack_spot(Vec3::ZERO, 0.0, 20.0, Vec3::new(0.0, 0.0, -80.0), 1.2);
    assert!((spot - Vec3::new(0.0, 0.0, -21.2)).length() < 1e-4);

    let corner_clamp = wall_attack_spot(Vec3::ZERO, 0.0, 20.0, Vec3::new(25.0, 0.0, -80.0), 1.2);
    assert!((corner_clamp - Vec3::new(19.0, 0.0, -21.2)).length() < 1e-4);

    let anchor = guard_anchor_point(Vec3::ZERO, 0.0, 20.0, 3.0);
    assert!((anchor - Vec3::new(0.0, 0.0, -17.0)).length() < 1e-4);
}

#[test]
fn camp_nights_ten_day_away_sim() {
    let cfg = CampNightsConfig::from_repo().unwrap();
    let mut nights = CampNights::new(cfg);
    let far_player = Vec3::new(500.0, 0.0, 0.0);

    let mut warnings = 0usize;
    let mut away_probes = 0usize;
    let mut away_sieges = Vec::new();
    let mut wall_hp = 500.0_f32;

    for day in 1..=8 {
        for hour_i in 0..24 {
            let mut input = base_input(day, hour_i as f32, far_player, 1, wall_hp, 500.0, &[]);
            input.dt = 60.0;
            let out = nights.tick(input);
            wall_hp = (wall_hp - out.wall_damage).max(0.0);
            for ev in out.events {
                match ev {
                    CampNightEvent::WarningStarted { .. } => warnings += 1,
                    CampNightEvent::AwayResolved {
                        kind: NightKind::Probe,
                        wall_damage,
                    } => {
                        assert_eq!(wall_damage, 0.0);
                        away_probes += 1;
                    }
                    CampNightEvent::AwayResolved {
                        kind: NightKind::Siege,
                        wall_damage,
                    } => away_sieges.push((day, wall_damage)),
                    other => panic!("unexpected event in away sim: {other:?}"),
                }
            }
        }
    }

    assert_eq!(warnings, 1, "expected one warning for night 5 siege");
    assert_eq!(away_probes, 7, "nights 1-4 and 6-8 are probes");
    assert_eq!(away_sieges, vec![(5, 250.0)]);
    assert_eq!(wall_hp, 250.0);
    assert_eq!(nights.to_save()["nextSiegeDay"], 10);
}

#[test]
fn camp_nights_away_damage_and_repair_take() {
    assert_eq!(away_siege_damage(500.0, 500.0, 0.5), 250.0);
    assert_eq!(away_siege_damage(100.0, 500.0, 0.5), 100.0);
    assert_eq!(away_siege_damage(0.0, 500.0, 0.5), 0.0);

    let hp_per_item = HashMap::from([
        ("wood".to_string(), 25.0),
        ("scrap_metal".to_string(), 50.0),
    ]);
    let order = vec!["wood".to_string(), "scrap_metal".to_string()];

    let take1 = repair_take(
        &|id| match id {
            "wood" => 10,
            "scrap_metal" => 10,
            _ => 0,
        },
        120.0,
        &hp_per_item,
        &order,
        5,
    );
    assert_eq!(take1, vec![("wood".to_string(), 5)]);

    let take2 = repair_take(
        &|id| match id {
            "wood" => 0,
            "scrap_metal" => 3,
            _ => 0,
        },
        30.0,
        &hp_per_item,
        &order,
        5,
    );
    assert_eq!(take2, vec![("scrap_metal".to_string(), 1)]);
}

#[test]
fn camp_nights_save_load_and_old_saves() {
    let cfg = CampNightsConfig::from_repo().unwrap();
    let mut nights = CampNights::new(cfg.clone());
    nights.force_tonight(NightKind::Siege, 7, 12.0);
    let saved = nights.to_save();

    let mut other = CampNights::new(cfg.clone());
    assert!(other.load_save(&saved));
    assert_eq!(other.to_save(), saved);

    // Empty JSON (old save without key / fields) loads defaults cleanly.
    assert!(other.load_save(&serde_json::json!({})));
    assert_eq!(
        serde_json::from_value::<CampNightsSave>(other.to_save()).unwrap(),
        CampNightsSave::default()
    );

    // Old partial save without pendingYard/breached defaults both to false.
    assert!(other.load_save(&serde_json::json!({
        "nextSiegeDay": 10,
        "lastNightDay": 5
    })));
    assert!(other.traders_open());

    // Bad JSON value resets to defaults and returns false.
    assert!(!other.load_save(&serde_json::json!("corrupt")));
    assert_eq!(
        serde_json::from_value::<CampNightsSave>(other.to_save()).unwrap(),
        CampNightsSave::default()
    );
}

#[test]
fn camp_nights_event_messages_and_danger() {
    let events = [
        (
            CampNightEvent::WarningStarted { hours_left: 23.2 },
            true,
            false,
        ),
        (
            CampNightEvent::SpawnAttack {
                kind: NightKind::Probe,
                size: 6,
                brutes: 0,
                spawn_dist: 60.0,
            },
            true,
            false,
        ),
        (
            CampNightEvent::SpawnAttack {
                kind: NightKind::Siege,
                size: 20,
                brutes: 2,
                spawn_dist: 60.0,
            },
            true,
            true,
        ),
        (CampNightEvent::SpawnYard { size: 6 }, true, true),
        (
            CampNightEvent::AwayResolved {
                kind: NightKind::Probe,
                wall_damage: 0.0,
            },
            false,
            false,
        ),
        (
            CampNightEvent::AwayResolved {
                kind: NightKind::Siege,
                wall_damage: 250.0,
            },
            true,
            false,
        ),
        (CampNightEvent::WallsBreached, true, true),
        (CampNightEvent::YardCleared, true, false),
        (
            CampNightEvent::AttackOver {
                kind: NightKind::Probe,
            },
            true,
            false,
        ),
        (
            CampNightEvent::AttackOver {
                kind: NightKind::Siege,
            },
            true,
            false,
        ),
    ];

    for (ev, expect_msg, expect_danger) in events {
        assert_eq!(event_message(&ev).is_some(), expect_msg, "{ev:?}");
        assert_eq!(event_is_danger(&ev), expect_danger, "{ev:?}");
    }
}
