//! Pure tests for camp nights (`game_camp/src/camp_nights/`).

use std::collections::HashMap;
use std::f32::consts::FRAC_PI_2;

use glam::Vec3;
use game::camp_upgrades::{CampUpgradeState, CampUpgradesConfig};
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

/// One night with `walkers` walkers banging at the north wall (1.2 m outside), the player at camp.
/// Real `data/camp_nights.json` values. Walkers never die (no guard shoots), and they bang all the
/// time: a 20 s Bang ends, they wander, and `CampNights` re-orders BangAt on the next frame.
/// Returns (seconds from night start to the spawn, seconds from spawn to the breach, HP removed,
/// wall damage of the first frame after spawn).
fn night_fix_probe_run(kind: NightKind, test_mode: bool, wall_hp0: f32, wall_hp_max: f32, walkers: u64) -> (f32, Option<f32>, f32, f32) {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    let mut nights = CampNights::new(cfg.clone());
    nights.set_test_mode(test_mode);
    nights.force_tonight(kind, 1, 20.0);
    let spot = to_world(Vec3::ZERO, 0.0, 0.0, -(20.0 + cfg.attack_spot_out_m));
    let dt = 1.0_f32 / 60.0;
    let (mut hour, mut wall_hp, mut removed) = (20.0_f32, wall_hp0, 0.0_f32);
    let (mut spawn_at, mut breach_at, mut first_dmg) = (None::<f32>, None::<f32>, None::<f32>);
    let mut t = 0.0_f32;
    while hour < 30.0 && breach_at.is_none() {
        let zombies: Vec<NightZombie<'_>> = (1..=walkers)
            .map(|id| NightZombie { id, kind: "walker", position: spot, banging: true })
            .collect();
        let input = CampNightInput {
            dt,
            day: 1,
            hour: hour % 24.0,
            camp_center: Vec3::ZERO,
            camp_yaw: 0.0,
            wall_radius: 20.0,
            player: Vec3::ZERO,
            walls_level: 1,
            wall_hp,
            wall_hp_max,
            zombies: &zombies,
        };
        let out = nights.tick(input);
        if out.events.iter().any(|e| matches!(e, CampNightEvent::SpawnAttack { .. })) {
            spawn_at = Some(t);
            nights.set_attackers((1..=walkers).collect());
        } else if spawn_at.is_some() && first_dmg.is_none() {
            first_dmg = Some(out.wall_damage);
        }
        let hit = out.wall_damage.min(wall_hp);
        wall_hp -= hit;
        removed += hit;
        if out.events.iter().any(|e| matches!(e, CampNightEvent::WallsBreached)) || wall_hp <= 0.0 && spawn_at.is_some() {
            breach_at = Some(t);
        }
        t += dt;
        hour += dt / 3600.0;
    }
    let spawn_at = spawn_at.expect("the probe must spawn its attack");
    let breach_after = breach_at.map(|b| b - spawn_at);
    (spawn_at, breach_after, removed, first_dmg.unwrap_or(0.0))
}

#[test]
fn night_fix_probe_real_wall_damage_one_probe() {
    let wall_hp_max = CampUpgradesConfig::load_default()
        .expect("data/camp_upgrades.json must load")
        .effects(&CampUpgradeState { walls_level: 1, ..Default::default() })
        .wall_hp_max;
    assert_eq!(wall_hp_max, 500.0, "level-1 wall HP from data/camp_upgrades.json");

    let (spawn_at, breach_after, removed, first_dmg) =
        night_fix_probe_run(NightKind::Probe, false, wall_hp_max, wall_hp_max, 6);
    let breach_after = breach_after.expect("6 walkers that never die breach the level-1 wall");
    println!(
        "night_fix probe (real data, 6 walkers, no guards): spawn at {spawn_at:.1} s into the night, \
         breach {breach_after:.1} s after spawn, HP removed {removed:.0} of {wall_hp_max:.0}, \
         first frame {first_dmg:.4} HP (= 6 x 1.0 HP/s x 1/60 s)"
    );
    assert!((spawn_at - 30.0).abs() < 0.1, "spawn after attackDelaySec 30 s, got {spawn_at}");
    assert!((first_dmg - 6.0 / 60.0).abs() < 1e-4, "6 walkers at 1.0 HP/s, no test multiplier");
    assert!((80.0..=90.0).contains(&breach_after), "500 HP at 6 HP/s is about 83 s, got {breach_after}");
    assert!((removed - wall_hp_max).abs() < 1e-3, "the whole wall goes before the breach");
}

#[test]
fn night_fix_probe_has_no_test_multiplier_siege_keeps_it() {
    let cfg = CampNightsConfig::from_repo().expect("data/camp_nights.json must load");
    assert_eq!(cfg.test_mode.probe_wall_damage_mult, 1.0);
    assert_eq!(cfg.test_mode.wall_damage_mult, 10.0);

    let (_, _, _, probe_first) = night_fix_probe_run(NightKind::Probe, true, 500.0, 500.0, 6);
    assert!((probe_first - 6.0 / 60.0).abs() < 1e-4, "test-run probe keeps real damage, got {probe_first}");

    let (_, _, _, siege_first) = night_fix_probe_run(NightKind::Siege, true, 500.0, 500.0, 6);
    assert!((siege_first - 10.0 * 6.0 / 60.0).abs() < 1e-3, "test-run siege keeps x10, got {siege_first}");
}
