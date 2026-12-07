use glam::Vec3;
use serde_json::Value;

use game::building::siege::{SiegeAttacker, SiegeEvent, SiegeSystem};
use game::building::BaseState;

use crate::siege_tests::{load_build, load_siege, place_part};

#[test]
fn zombie_beyond_active_range_does_nothing() {
    let build = load_build();
    let cfg = load_siege();
    let mut base = BaseState::default();
    let wall_id = place_part(
        &mut base,
        &build,
        "wall",
        Vec3::new(1.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        None,
    );
    let start_hp = base.get(wall_id).unwrap().hp;

    let mut sys = SiegeSystem::new(cfg.clone());
    let player = Vec3::new(cfg.active_range + 5.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    let attackers = [SiegeAttacker {
        id: 1,
        kind: "brute",
        position: Vec3::ZERO,
        chasing: true,
    }];

    let frame = sys.tick(&mut base, &build, &attackers, player, cfg.hit_interval);
    assert!(frame.events.is_empty());
    assert!(!sys.under_attack());
    assert!((base.get(wall_id).unwrap().hp - start_hp).abs() < 1e-4);
}

#[test]
fn non_chasing_zombie_does_nothing() {
    let build = load_build();
    let cfg = load_siege();
    let mut base = BaseState::default();
    let wall_id = place_part(
        &mut base,
        &build,
        "wall",
        Vec3::new(1.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        None,
    );
    let start_hp = base.get(wall_id).unwrap().hp;

    let mut sys = SiegeSystem::new(cfg.clone());
    let player = Vec3::new(5.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    let attackers = [SiegeAttacker {
        id: 1,
        kind: "brute",
        position: Vec3::ZERO,
        chasing: false,
    }];

    let frame = sys.tick(&mut base, &build, &attackers, player, cfg.hit_interval);
    assert!(frame.events.is_empty());
    assert!((base.get(wall_id).unwrap().hp - start_hp).abs() < 1e-4);
}

#[test]
fn wall_behind_zombie_not_toward_player_is_not_hit() {
    let build = load_build();
    let cfg = load_siege();
    let mut base = BaseState::default();
    let behind_id = place_part(
        &mut base,
        &build,
        "wall",
        Vec3::new(-1.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        None,
    );
    let start_hp = base.get(behind_id).unwrap().hp;

    let mut sys = SiegeSystem::new(cfg.clone());
    let player = Vec3::new(5.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    let attackers = [SiegeAttacker {
        id: 1,
        kind: "brute",
        position: Vec3::ZERO,
        chasing: true,
    }];

    let frame = sys.tick(&mut base, &build, &attackers, player, cfg.hit_interval);
    assert!(frame.events.is_empty());
    assert!((base.get(behind_id).unwrap().hp - start_hp).abs() < 1e-4);
}

#[test]
fn max_attackers_caps_hits_and_prioritizes_nearest_to_player() {
    let build = load_build();
    let mut cfg = load_siege();
    cfg.max_attackers = 2; // new: DECISIONS 2026-11-23

    let mut base = BaseState::default();
    let _wall = place_part(
        &mut base,
        &build,
        "wall",
        Vec3::new(1.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        None,
    );

    let mut sys = SiegeSystem::new(cfg.clone());
    let player = Vec3::new(5.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    // Attacker 10 is farthest from player, 20 and 30 are closer.
    let attackers = [
        SiegeAttacker {
            id: 10,
            kind: "walker",
            position: Vec3::new(-0.4, 0.0, 0.0), // new: DECISIONS 2026-11-23
            chasing: true,
        },
        SiegeAttacker {
            id: 20,
            kind: "walker",
            position: Vec3::new(0.2, 0.0, 0.0), // new: DECISIONS 2026-11-23
            chasing: true,
        },
        SiegeAttacker {
            id: 30,
            kind: "walker",
            position: Vec3::new(0.5, 0.0, 0.0), // new: DECISIONS 2026-11-23
            chasing: true,
        },
    ];

    let frame = sys.tick(&mut base, &build, &attackers, player, cfg.hit_interval);
    let hit_ids: Vec<u32> = frame
        .events
        .iter()
        .filter_map(|e| match e {
            SiegeEvent::Hit { attacker, .. } => Some(*attacker),
            _ => None,
        })
        .collect();
    assert_eq!(hit_ids, vec![30, 20]);
}

#[test]
fn two_attackers_on_breaking_part_do_not_double_report() {
    let build = load_build();
    let cfg = load_siege();
    let mut base = BaseState::default();
    let wall_id = place_part(
        &mut base,
        &build,
        "wall",
        Vec3::new(1.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        Some(5.0),                // new: DECISIONS 2026-11-23
    );

    let mut sys = SiegeSystem::new(cfg.clone());
    let player = Vec3::new(5.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    let attackers = [
        SiegeAttacker {
            id: 1,
            kind: "brute",
            position: Vec3::new(0.2, 0.0, 0.0), // new: DECISIONS 2026-11-23
            chasing: true,
        },
        SiegeAttacker {
            id: 2,
            kind: "brute",
            position: Vec3::new(0.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
            chasing: true,
        },
    ];

    let frame = sys.tick(&mut base, &build, &attackers, player, cfg.hit_interval);
    let hits = frame
        .events
        .iter()
        .filter(|e| matches!(e, SiegeEvent::Hit { part_id, .. } if *part_id == wall_id))
        .count();
    let breaks = frame
        .events
        .iter()
        .filter(|e| matches!(e, SiegeEvent::Broken { part_id, .. } if *part_id == wall_id))
        .count();

    assert_eq!(hits, 1);
    assert_eq!(breaks, 1);
    assert!(frame.geometry_changed);
}

#[test]
fn timer_map_is_cleaned_when_attackers_disappear() {
    let build = load_build();
    let cfg = load_siege();
    let mut base = BaseState::default();
    place_part(
        &mut base,
        &build,
        "wall",
        Vec3::new(1.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        None,
    );

    let mut sys = SiegeSystem::new(cfg.clone());
    let player = Vec3::new(5.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    let half_step = cfg.hit_interval * 0.5; // new: DECISIONS 2026-11-23

    let attackers = [
        SiegeAttacker {
            id: 1,
            kind: "walker",
            position: Vec3::ZERO,
            chasing: true,
        },
        SiegeAttacker {
            id: 2,
            kind: "walker",
            position: Vec3::new(0.0, 0.0, 0.2), // new: DECISIONS 2026-11-23
            chasing: true,
        },
    ];
    sys.tick(&mut base, &build, &attackers, player, half_step);
    assert_eq!(sys.tracked_attackers(), 2);

    // Drop attacker 2: only attacker 1 remains tracked.
    sys.tick(&mut base, &build, &attackers[..1], player, 0.1); // new: DECISIONS 2026-11-23
    assert_eq!(sys.tracked_attackers(), 1);

    // Re-adding attacker 2 starts its timer fresh, so a 0.6s tick must not trigger a hit yet.
    let frame = sys.tick(&mut base, &build, &attackers[1..], player, half_step);
    assert!(frame.events.is_empty());
    assert_eq!(sys.tracked_attackers(), 1);
}

#[test]
fn alert_fades_to_zero_and_clear_resets_state() {
    let build = load_build();
    let cfg = load_siege();
    let mut base = BaseState::default();
    place_part(
        &mut base,
        &build,
        "wall",
        Vec3::new(1.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        None,
    );

    let mut sys = SiegeSystem::new(cfg.clone());
    let player = Vec3::new(5.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    let attackers = [SiegeAttacker {
        id: 1,
        kind: "walker",
        position: Vec3::ZERO,
        chasing: true,
    }];

    sys.tick(&mut base, &build, &attackers, player, cfg.hit_interval);
    assert!(sys.under_attack());
    assert!((sys.alert_fraction() - 1.0).abs() < 1e-4);

    // Fade halfway with no attackers.
    sys.tick(&mut base, &build, &[], player, cfg.alert_seconds * 0.5); // new: DECISIONS 2026-11-23
    assert!(sys.under_attack());
    assert!((sys.alert_fraction() - 0.5).abs() < 1e-4);

    // Fade all the way to 0.
    sys.tick(&mut base, &build, &[], player, cfg.alert_seconds);
    assert!(!sys.under_attack());
    assert!(sys.alert_fraction().abs() < 1e-4);

    // Trigger again and verify `clear` wipes both alert and timers.
    sys.tick(&mut base, &build, &attackers, player, cfg.hit_interval);
    assert!(sys.under_attack());
    assert_eq!(sys.tracked_attackers(), 1);
    sys.clear();
    assert!(!sys.under_attack());
    assert!(sys.alert_fraction().abs() < 1e-4);
    assert_eq!(sys.tracked_attackers(), 0);
}

#[test]
fn siege_json_loads_and_covers_all_zombie_types_and_balance_targets() {
    let cfg = load_siege();
    let build = load_build();

    let zombies_text = std::fs::read_to_string(paths::repo_path("data/zombies.json"))
        .expect("data/zombies.json should load");
    let zombies_json: Value =
        serde_json::from_str(&zombies_text).expect("data/zombies.json should parse");
    let types = zombies_json["types"]
        .as_object()
        .expect("zombies.json should have a types object");

    for kind in types.keys() {
        assert!(
            cfg.damage.contains_key(kind),
            "data/siege.json is missing damage entry for zombie type '{kind}'"
        );
        assert!(
            cfg.damage_for(kind) > 0.0,
            "damage for zombie type '{kind}' must be positive"
        );
    }

    // Balance verification against basic wall HP in data/build_parts.json:
    // ~30s vs 3 walkers and ~10s vs 1 brute.
    let wall_hp = build.get("wall").expect("wall exists").hp;
    let three_walker_dps = 3.0 * cfg.damage_for("walker") / cfg.hit_interval; // new: DECISIONS 2026-11-23
    let brute_dps = cfg.damage_for("brute") / cfg.hit_interval;
    let walker_ttl = wall_hp / three_walker_dps;
    let brute_ttl = wall_hp / brute_dps;

    assert!(
        (25.0..=35.0).contains(&walker_ttl), // new: DECISIONS 2026-11-23
        "3 walkers should break a basic wall in ~30s, got {walker_ttl:.1}s"
    );
    assert!(
        (8.0..=12.0).contains(&brute_ttl), // new: DECISIONS 2026-11-23
        "1 brute should break a basic wall in ~10s, got {brute_ttl:.1}s"
    );
}
