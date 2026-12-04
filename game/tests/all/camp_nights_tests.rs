//! Pure tests for camp nights (`game_camp/src/camp_nights/`).

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use glam::Vec3;
use paths::repo_path;
use game::camp_nights::{
    away_siege_damage, event_is_danger, event_message, first_siege_day, guard_anchor_point,
    hours_until_siege, inside_ring, is_night_hour, night_day, repair_take, ring_distance,
    to_local, to_world, wall_attack_spot, AttackerOrder, CampNightEvent, CampNightHud,
    CampNightInput, CampNights, CampNightsConfig, CampNightsSave, CampNightsTestMode, NightKind,
    NightZombie,
};

fn base_input<'a>(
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
fn camp_nights_near_attack_orders_damage_and_zero_walls() {
    let cfg = CampNightsConfig::from_repo().unwrap();
    let mut nights = CampNights::new(cfg);
    let near_player = Vec3::new(0.0, 0.0, 0.0);

    // Night 1 probe after 30 s
    let mut spawned = None;
    for _ in 0..30 {
        let out = nights.tick(base_input(1, 21.0, near_player, 1, 500.0, 500.0, &[]));
        for ev in out.events {
            if let CampNightEvent::SpawnAttack {
                kind,
                size,
                brutes,
                spawn_dist,
            } = ev
            {
                spawned = Some((kind, size, brutes, spawn_dist));
            }
        }
    }
    assert_eq!(spawned, Some((NightKind::Probe, 6, 0, 60.0)));
    assert!(nights.attack_active());
    assert_eq!(nights.attack_kind(), Some(NightKind::Probe));

    // Banging walker 1.2 m outside north wall deals 1.0 dmg/s and gets BangAt order.
    nights.set_attackers(vec![101]);
    let z = [NightZombie {
        id: 101,
        kind: "walker",
        position: Vec3::new(0.0, 0.0, -21.2),
        banging: true,
    }];
    let out = nights.tick(base_input(1, 21.0, near_player, 1, 500.0, 500.0, &z));
    assert!((out.wall_damage - 1.0).abs() < 1e-4);
    assert_eq!(
        out.orders,
        vec![(101, AttackerOrder::BangAt(Vec3::new(0.0, 0.0, -21.2)))]
    );

    // Morning ends the attack.
    let out = nights.tick(base_input(2, 6.5, near_player, 1, 499.0, 500.0, &z));
    assert!(out
        .events
        .contains(&CampNightEvent::AttackOver {
            kind: NightKind::Probe
        }));
    assert!(!nights.attack_active());

    // Night 5 siege spawns 20 + 2 brutes; walls level 0 gives EnterYard and no wall damage.
    nights.force_tonight(NightKind::Siege, 5, 21.0);
    let mut siege_spawn = None;
    for _ in 0..30 {
        let out = nights.tick(base_input(5, 21.0, near_player, 0, 0.0, 0.0, &[]));
        for ev in out.events {
            if let CampNightEvent::SpawnAttack {
                kind,
                size,
                brutes,
                ..
            } = ev
            {
                siege_spawn = Some((kind, size, brutes));
            }
        }
    }
    assert_eq!(siege_spawn, Some((NightKind::Siege, 20, 2)));
    nights.set_attackers(vec![201]);
    let z0 = [NightZombie {
        id: 201,
        kind: "brute",
        position: Vec3::new(0.0, 0.0, -21.2),
        banging: true,
    }];
    let out = nights.tick(base_input(5, 21.0, near_player, 0, 0.0, 0.0, &z0));
    assert_eq!(out.wall_damage, 0.0);
    assert_eq!(out.orders, vec![(201, AttackerOrder::EnterYard(Vec3::ZERO))]);

    // Clearing attackers ends the attack.
    let out = nights.tick(base_input(5, 21.1, near_player, 0, 0.0, 0.0, &[]));
    assert!(out
        .events
        .contains(&CampNightEvent::AttackOver {
            kind: NightKind::Siege
        }));
}

#[test]
fn camp_nights_breach_and_yard_cleared() {
    let cfg = CampNightsConfig::from_repo().unwrap();
    let mut nights = CampNights::new(cfg);
    nights.force_tonight(NightKind::Siege, 5, 21.0);
    let player = Vec3::ZERO;
    for _ in 0..30 {
        nights.tick(base_input(5, 21.0, player, 1, 5.0, 500.0, &[]));
    }
    nights.set_attackers(vec![1]);

    // Brute deals 8 HP/s, taking 5 HP wall to 0 -> WallsBreached once.
    let z_outside = [NightZombie {
        id: 1,
        kind: "brute",
        position: Vec3::new(0.0, 0.0, -21.2),
        banging: true,
    }];
    let out = nights.tick(base_input(5, 21.0, player, 1, 5.0, 500.0, &z_outside));
    assert!(out.events.contains(&CampNightEvent::WallsBreached));
    assert!(!nights.traders_open());
    assert!(!nights.camp_safe());

    // Subsequent tick at 0 HP with zombie inside does not fire WallsBreached again.
    let z_inside = [NightZombie {
        id: 1,
        kind: "brute",
        position: Vec3::new(0.0, 0.0, -5.0),
        banging: false,
    }];
    let out2 = nights.tick(base_input(5, 21.1, player, 1, 0.0, 500.0, &z_inside));
    assert!(!out2.events.contains(&CampNightEvent::WallsBreached));
    assert!(!nights.traders_open());

    // Empty yard clears breach and reopens traders.
    let out3 = nights.tick(base_input(5, 21.2, player, 1, 0.0, 500.0, &[]));
    assert!(out3.events.contains(&CampNightEvent::YardCleared));
    assert!(nights.traders_open());
    assert!(nights.camp_safe());
}

#[test]
fn camp_nights_away_breach_and_pending_yard_return() {
    let cfg = CampNightsConfig::from_repo().unwrap();
    let mut nights = CampNights::new(cfg.clone());
    nights.force_tonight(NightKind::Siege, 5, 21.0);
    let far = Vec3::new(500.0, 0.0, 0.0);

    let mut breached = false;
    for _ in 0..30 {
        let out = nights.tick(base_input(5, 21.0, far, 1, 100.0, 500.0, &[]));
        if out.events.contains(&CampNightEvent::WallsBreached) {
            breached = true;
        }
    }
    assert!(breached, "away siege at 100/500 HP must breach walls");
    assert!(!nights.traders_open());

    // While player stays away, YardCleared must not fire even with empty zombie list.
    let out_away = nights.tick(base_input(6, 10.0, far, 1, 0.0, 500.0, &[]));
    assert!(!out_away.events.contains(&CampNightEvent::YardCleared));
    assert!(!nights.traders_open());

    // Save & reload preserves breach and pending_yard.
    let saved = nights.to_save();
    assert_eq!(saved["pendingYard"], true);
    assert_eq!(saved["breached"], true);
    let mut reloaded = CampNights::new(cfg);
    assert!(reloaded.load_save(&saved));
    assert!(!reloaded.traders_open());

    // Player walks within nearCampM -> SpawnYard fires, pending_yard clears, still breached.
    let out_return = reloaded.tick(base_input(6, 12.0, Vec3::new(100.0, 0.0, 0.0), 1, 0.0, 500.0, &[]));
    assert!(out_return
        .events
        .contains(&CampNightEvent::SpawnYard { size: 6 }));
    assert!(!out_return.events.contains(&CampNightEvent::YardCleared));
    assert!(!reloaded.traders_open());
    assert_eq!(reloaded.to_save()["pendingYard"], false);

    // With spawned zombie inside the ring, traders remain closed.
    let yard_z = [NightZombie {
        id: 77,
        kind: "walker",
        position: Vec3::new(2.0, 0.0, 2.0),
        banging: false,
    }];
    let out_fight = reloaded.tick(base_input(6, 12.1, Vec3::ZERO, 1, 0.0, 500.0, &yard_z));
    assert!(!out_fight.events.contains(&CampNightEvent::YardCleared));
    assert!(!reloaded.traders_open());

    // Once yard zombies are gone, YardCleared fires and traders reopen.
    let out_clear = reloaded.tick(base_input(6, 12.2, Vec3::ZERO, 1, 0.0, 500.0, &[]));
    assert!(out_clear.events.contains(&CampNightEvent::YardCleared));
    assert!(reloaded.traders_open());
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
fn camp_nights_hud_map_smoke_and_test_mode() {
    let cfg = CampNightsConfig::from_repo().unwrap();
    let mut nights = CampNights::new(cfg);

    // Warning 8 h before night 5 siege -> smoke + non-danger HUD + map warning.
    nights.tick(base_input(5, 12.0, Vec3::ZERO, 1, 250.0, 500.0, &[]));
    assert!(nights.red_smoke());
    assert_eq!(
        nights.hud(),
        Some(&CampNightHud {
            text: "Siege at nightfall in 8 h".to_string(),
            wall_fraction: Some(0.5),
            danger: false,
        })
    );
    assert_eq!(nights.map_warning(), Some("Siege in 8 h"));
    assert_eq!(nights.guard_anchor(), None);

    // force_tonight + test mode spawns after 3 s at 30 m with 10x wall damage.
    nights.set_test_mode(true);
    nights.force_tonight(NightKind::Siege, 5, 21.0);
    let mut spawn_dist = None;
    for _ in 0..3 {
        let out = nights.tick(base_input(5, 21.0, Vec3::ZERO, 1, 500.0, 500.0, &[]));
        for ev in out.events {
            if let CampNightEvent::SpawnAttack { spawn_dist: d, .. } = ev {
                spawn_dist = Some(d);
            }
        }
    }
    assert_eq!(spawn_dist, Some(30.0));
    assert!(nights.red_smoke());
    assert!(nights.hud().is_some_and(|h| h.danger));
    assert_eq!(nights.map_warning(), Some("Siege now!"));
    assert!(nights.guard_anchor().is_some());

    nights.set_attackers(vec![9]);
    let z = [NightZombie {
        id: 9,
        kind: "walker",
        position: Vec3::new(0.0, 0.0, -21.2),
        banging: true,
    }];
    let out = nights.tick(base_input(5, 21.0, Vec3::ZERO, 1, 500.0, 500.0, &z));
    assert!((out.wall_damage - 10.0).abs() < 1e-4);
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

#[test]
fn camp_nights_pending_drops_at_morning_and_caps_attackers() {
    let cfg = CampNightsConfig::from_repo().unwrap();
    let mut nights = CampNights::new(cfg);

    // Night starts at 21:00 -> pending attack; morning at 06:30 drops it silently.
    let out1 = nights.tick(base_input(1, 21.0, Vec3::ZERO, 1, 500.0, 500.0, &[]));
    assert!(out1.events.is_empty());
    assert_eq!(nights.attack_kind(), Some(NightKind::Probe));
    let out2 = nights.tick(base_input(2, 6.5, Vec3::ZERO, 1, 500.0, 500.0, &[]));
    assert!(out2.events.is_empty());
    assert_eq!(nights.attack_kind(), None);

    // Max 24 banging attackers count toward wall damage.
    nights.force_tonight(NightKind::Siege, 5, 21.0);
    for _ in 0..30 {
        nights.tick(base_input(5, 21.0, Vec3::ZERO, 1, 500.0, 500.0, &[]));
    }
    let ids: Vec<u64> = (1..=26).collect();
    let zombies: Vec<NightZombie<'_>> = ids
        .iter()
        .map(|&id| NightZombie {
            id,
            kind: "walker",
            position: Vec3::new(0.0, 0.0, -21.2),
            banging: true,
        })
        .collect();
    nights.set_attackers(ids);
    let out3 = nights.tick(base_input(5, 21.0, Vec3::ZERO, 1, 500.0, 500.0, &zombies));
    assert!((out3.wall_damage - 24.0).abs() < 1e-4);
}

/// Attacker state in the pure sim, mirroring the real brain: Wander takes a BangAt order, Walk
/// reaches the wall, Bang lasts `bangSeconds`, then Wander again (`frame_camp_nights` re-orders
/// only Idle, Wander and Eat).
#[derive(Clone, Copy, Debug, PartialEq)]
enum SimState {
    Wander,
    Walk(f32),
    Bang(f32),
}

#[derive(Clone, Copy, Debug)]
struct SimZombie {
    id: u64,
    state: SimState,
    banged: bool,
}

/// Totals from one simulated night.
#[derive(Debug, Default)]
struct NightSimRun {
    lost: f32,
    breached: bool,
    reorders: usize,
    attack_over: bool,
}

const SIM_DT: f32 = 1.0 / 60.0;
const SIM_WALK_SEC: f32 = 2.0; // test: time from the spawn to the wall spot (not a game number)

/// `bangSeconds` from `data/zombies.json` (`behaviour` block).
fn sim_bang_seconds() -> f32 {
    let text = std::fs::read_to_string(repo_path("data/zombies.json")).expect("data/zombies.json");
    let v: serde_json::Value = serde_json::from_str(&text).expect("zombies.json parses");
    v["behaviour"]["bangSeconds"].as_f64().expect("behaviour.bangSeconds") as f32
}

/// Runs `secs` seconds from 20:00 on `day` with `walkers` walkers spawned 2 m outside the north wall
/// (no guard kills). The wall is level 1 with `wall_hp` HP (updated in place). `nights` keeps its state
/// across calls, so a second call is the next night.
fn sim_night(nights: &mut CampNights, day: i32, walkers: u64, wall_hp: &mut f32, secs: f32) -> NightSimRun {
    let bang = sim_bang_seconds();
    let spot = to_world(Vec3::ZERO, 0.0, 0.0, -22.0);
    let mut zombies: Vec<SimZombie> = Vec::new();
    let mut run = NightSimRun::default();
    let (mut hour, mut t) = (20.0_f32, 0.0_f32);
    while t < secs {
        let view: Vec<NightZombie<'_>> = zombies
            .iter()
            .map(|z| NightZombie {
                id: z.id,
                kind: "walker",
                position: spot,
                banging: matches!(z.state, SimState::Bang(_)),
            })
            .collect();
        let input = CampNightInput {
            dt: SIM_DT,
            day,
            hour: hour % 24.0,
            camp_center: Vec3::ZERO,
            camp_yaw: 0.0,
            wall_radius: 20.0,
            player: Vec3::ZERO,
            walls_level: 1,
            wall_hp: *wall_hp,
            wall_hp_max: 500.0,
            zombies: &view,
        };
        let out = nights.tick(input);
        for ev in &out.events {
            match ev {
                CampNightEvent::SpawnAttack { .. } => {
                    zombies = (1..=walkers)
                        .map(|id| SimZombie { id, state: SimState::Wander, banged: false })
                        .collect();
                    nights.set_attackers((1..=walkers).collect());
                }
                CampNightEvent::WallsBreached => run.breached = true,
                CampNightEvent::AttackOver { .. } => run.attack_over = true,
                _ => {}
            }
        }
        let hit = out.wall_damage.min(*wall_hp);
        *wall_hp -= hit;
        run.lost += hit;
        for (id, order) in &out.orders {
            if let AttackerOrder::BangAt(_) = order
                && let Some(z) = zombies.iter_mut().find(|z| z.id == *id)
                && z.state == SimState::Wander
            {
                if z.banged {
                    run.reorders += 1;
                }
                z.state = SimState::Walk(0.0);
            }
        }
        for z in &mut zombies {
            z.state = match z.state {
                SimState::Walk(w) if w + SIM_DT >= SIM_WALK_SEC => {
                    z.banged = true;
                    SimState::Bang(bang)
                }
                SimState::Walk(w) => SimState::Walk(w + SIM_DT),
                SimState::Bang(b) if b - SIM_DT <= 0.0 => SimState::Wander,
                SimState::Bang(b) => SimState::Bang(b - SIM_DT),
                SimState::Wander => SimState::Wander,
            };
        }
        t += SIM_DT;
        hour += SIM_DT / 3600.0;
    }
    run
}

fn night_probe_nights(cfg: CampNightsConfig, test_mode: bool) -> CampNights {
    let mut nights = CampNights::new(cfg);
    nights.set_test_mode(test_mode);
    nights.force_tonight(NightKind::Probe, 1, 20.0);
    nights
}

#[test]
fn night_probe_six_walkers_bang_once_real_data() {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    assert!(cfg.probe_bangs_once, "probeBangsOnce is on in data");
    let mut nights = night_probe_nights(cfg, false);
    let mut wall_hp = 500.0_f32;
    let run = sim_night(&mut nights, 1, 6, &mut wall_hp, 120.0);
    println!("night_probe one probe, 6 walkers, no guards: HP lost {:.2} of 500, reorders {}", run.lost, run.reorders);
    // 6 walkers x 20 s Bang x 1.0 HP/s (walker) = 120 HP, the walk-in time does no damage.
    assert!((run.lost - 120.0).abs() < 0.5, "one bang each = about 120 HP, got {}", run.lost);
    assert!(!run.breached, "a probe never breaches the level-1 wall");
    assert_eq!(run.reorders, 0, "no attacker is ordered back to the wall after its bang");
    assert!(run.attack_over, "the probe ends once every attacker has finished its bang");
    assert_eq!(nights.attack_kind(), None);
}

#[test]
fn night_probe_siege_still_reorders() {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    let mut nights = CampNights::new(cfg);
    nights.force_tonight(NightKind::Siege, 1, 20.0);
    let mut wall_hp = 500.0_f32;
    let run = sim_night(&mut nights, 1, 6, &mut wall_hp, 120.0);
    assert!(run.reorders >= 6, "every siege attacker bangs again after its first bang, got {}", run.reorders);
    assert!(run.lost > 240.0, "a siege keeps banging: two bangs each at least, got {}", run.lost);
}

#[test]
fn night_probe_second_night_bangs_again() {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    let mut nights = CampNights::new(cfg);
    let mut wall_hp = 500.0_f32;
    let first = sim_night(&mut nights, 1, 6, &mut wall_hp, 120.0);
    let second = sim_night(&mut nights, 2, 6, &mut wall_hp, 120.0);
    assert!((first.lost - 120.0).abs() < 0.5, "night 1 probe about 120 HP, got {}", first.lost);
    assert!((second.lost - 120.0).abs() < 0.5, "night 2 probe bangs again (memory cleared), got {}", second.lost);
    assert_eq!(second.reorders, 0);
    assert!(!second.breached);
    assert!((wall_hp - 260.0).abs() < 1.0, "500 - 2 x 120, got {wall_hp}");
}

#[test]
fn night_probe_switch_off_restores_repeat_banging() {
    let mut cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    cfg.probe_bangs_once = false;
    let mut nights = night_probe_nights(cfg, false);
    let mut wall_hp = 500.0_f32;
    let run = sim_night(&mut nights, 1, 6, &mut wall_hp, 120.0);
    assert!(run.reorders >= 6, "switch off: probe attackers re-order like a siege, got {}", run.reorders);
    assert!(run.lost > 240.0, "switch off: probe keeps banging, got {}", run.lost);
}

#[test]
fn night_probe_test_run_keeps_real_damage() {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    assert_eq!(cfg.test_mode.probe_wall_damage_mult, 1.0);
    assert_eq!(cfg.test_mode.wall_damage_mult, 10.0);
    let mut nights = night_probe_nights(cfg, true);
    let mut wall_hp = 500.0_f32;
    let run = sim_night(&mut nights, 1, 6, &mut wall_hp, 60.0);
    assert!((run.lost - 120.0).abs() < 0.5, "test-run probe keeps real damage (x1), got {}", run.lost);
}

#[test]
fn night_probe_bangs_once_defaults_on_for_old_config() {
    let cfg = CampNightsConfig::from_json("{}").expect("empty config parses");
    assert!(cfg.probe_bangs_once, "a config without the key gets the default (on)");
}
