use glam::Vec3;
use game::camp_nights::{
    AttackerOrder, CampNightEvent, CampNightHud, CampNights, CampNightsConfig, NightKind,
    NightZombie,
};

use crate::camp_nights_tests::base_input;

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
