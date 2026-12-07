//! Unit and integration tests for zombie base siege logic and data balance.

use glam::{IVec2, Vec3};

use game::building::siege::{SiegeAttacker, SiegeConfig, SiegeEvent, SiegeSystem};
use game::building::{BaseState, BuildConfig, PlacedPart};

pub(crate) fn load_build() -> BuildConfig {
    BuildConfig::load_default().expect("data/build_parts.json should load")
}

pub(crate) fn load_siege() -> SiegeConfig {
    SiegeConfig::from_repo().expect("data/siege.json should load")
}

pub(crate) fn place_part(
    base: &mut BaseState,
    build: &BuildConfig,
    part_name: &str,
    pos: Vec3,
    hp_override: Option<f32>,
) -> u32 {
    let default_hp = build
        .get(part_name)
        .map(|d| d.hp)
        .expect("part should exist in build_parts.json");
    base.place_part(PlacedPart {
        part: part_name.to_string(),
        position: pos,
        hp: hp_override.unwrap_or(default_hp),
        ..Default::default()
    })
}

#[test]
fn walker_damages_blocking_wall_on_hit_interval_not_every_frame() {
    let build = load_build();
    let cfg = load_siege();
    let mut base = BaseState::default();
    let wall_id = place_part(&mut base, &build, "wall", Vec3::new(1.0, 0.0, 0.0), None); // new: DECISIONS 2026-11-23
    let start_hp = base.get(wall_id).expect("wall exists").hp;

    let mut sys = SiegeSystem::new(cfg.clone());
    let player = Vec3::new(5.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    let attackers = [SiegeAttacker {
        id: 1,
        kind: "walker",
        position: Vec3::ZERO,
        chasing: true,
    }];

    // Sub-interval frames should not deal damage yet.
    let small_dt = 0.2; // new: DECISIONS 2026-11-23
    for _ in 0..5 {
        let frame = sys.tick(&mut base, &build, &attackers, player, small_dt);
        assert!(frame.events.is_empty());
        assert!(!frame.geometry_changed);
        assert!(!sys.under_attack());
    }
    assert!((base.get(wall_id).unwrap().hp - start_hp).abs() < 1e-4);

    // Reaching hitInterval (1.2s total) deals exactly one walker hit.
    let frame = sys.tick(&mut base, &build, &attackers, player, small_dt);
    let expected = cfg.damage_for("walker");
    assert_eq!(
        frame.events,
        vec![SiegeEvent::Hit {
            attacker: 1,
            part_id: wall_id,
            amount: expected,
        }]
    );
    assert!((base.get(wall_id).unwrap().hp - (start_hp - expected)).abs() < 1e-4);
    assert!(sys.under_attack());
    assert!((sys.alert_fraction() - 1.0).abs() < 1e-4);

    // Immediately after a hit, the next frame must not hit again.
    let next = sys.tick(&mut base, &build, &attackers, player, small_dt);
    assert!(next.events.is_empty());
}

#[test]
fn brute_hits_harder_than_walker() {
    let build = load_build();
    let cfg = load_siege();
    let dt = cfg.hit_interval;
    let player = Vec3::new(5.0, 0.0, 0.0); // new: DECISIONS 2026-11-23

    let mut walker_base = BaseState::default();
    let w_wall = place_part(
        &mut walker_base,
        &build,
        "wall",
        Vec3::new(1.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        None,
    );
    let mut walker_sys = SiegeSystem::new(cfg.clone());
    let walker = [SiegeAttacker {
        id: 1,
        kind: "walker",
        position: Vec3::ZERO,
        chasing: true,
    }];
    let w_frame = walker_sys.tick(&mut walker_base, &build, &walker, player, dt);

    let mut brute_base = BaseState::default();
    let b_wall = place_part(
        &mut brute_base,
        &build,
        "wall",
        Vec3::new(1.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        None,
    );
    let mut brute_sys = SiegeSystem::new(cfg.clone());
    let brute = [SiegeAttacker {
        id: 2,
        kind: "brute",
        position: Vec3::ZERO,
        chasing: true,
    }];
    let b_frame = brute_sys.tick(&mut brute_base, &build, &brute, player, dt);

    let w_dmg = match w_frame.events[0] {
        SiegeEvent::Hit { amount, .. } => amount,
        _ => panic!("expected Hit"),
    };
    let b_dmg = match b_frame.events[0] {
        SiegeEvent::Hit { amount, .. } => amount,
        _ => panic!("expected Hit"),
    };

    assert!(b_dmg > w_dmg);
    assert!((b_dmg - cfg.damage_for("brute")).abs() < 1e-4);
    assert!(brute_base.get(b_wall).unwrap().hp < walker_base.get(w_wall).unwrap().hp);
}

#[test]
fn closed_door_takes_multiplier_and_open_door_is_ignored() {
    let build = load_build();
    let cfg = load_siege();
    let mut base = BaseState::default();
    let door_id = place_part(
        &mut base,
        &build,
        "wall_door",
        Vec3::new(1.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        None,
    );
    let start_hp = base.get(door_id).unwrap().hp;

    let mut sys = SiegeSystem::new(cfg.clone());
    let player = Vec3::new(5.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    let attackers = [SiegeAttacker {
        id: 1,
        kind: "walker",
        position: Vec3::ZERO,
        chasing: true,
    }];

    // Closed door takes walker damage * doorMultiplier.
    let frame = sys.tick(&mut base, &build, &attackers, player, cfg.hit_interval);
    let expected = cfg.damage_for("walker") * cfg.door_multiplier;
    assert_eq!(
        frame.events,
        vec![SiegeEvent::Hit {
            attacker: 1,
            part_id: door_id,
            amount: expected,
        }]
    );
    let hp_after_hit = base.get(door_id).unwrap().hp;
    assert!((hp_after_hit - (start_hp - expected)).abs() < 1e-4);

    // Opening the door makes it non-blocking, so it cannot be hit.
    assert!(base.toggle_door(door_id));
    let open_frame = sys.tick(&mut base, &build, &attackers, player, cfg.hit_interval);
    assert!(open_frame.events.is_empty());
    assert!((base.get(door_id).unwrap().hp - hp_after_hit).abs() < 1e-4);
}

#[test]
fn part_breaks_once_and_emits_broken_and_geometry_changed() {
    let build = load_build();
    let cfg = load_siege();
    let mut base = BaseState::default();
    let wall_pos = Vec3::new(1.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    let low_hp = 5.0; // new: DECISIONS 2026-11-23
    let wall_id = place_part(&mut base, &build, "wall", wall_pos, Some(low_hp));

    let mut sys = SiegeSystem::new(cfg.clone());
    let player = Vec3::new(5.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    let attackers = [SiegeAttacker {
        id: 1,
        kind: "brute",
        position: Vec3::ZERO,
        chasing: true,
    }];

    let frame = sys.tick(&mut base, &build, &attackers, player, cfg.hit_interval);
    assert!(frame.geometry_changed);
    assert!(base.get(wall_id).is_none());
    assert!(base.is_empty());

    let broken_events: Vec<_> = frame
        .events
        .iter()
        .filter(|e| matches!(e, SiegeEvent::Broken { .. }))
        .collect();
    assert_eq!(
        broken_events,
        vec![&SiegeEvent::Broken {
            part_id: wall_id,
            position: wall_pos,
        }]
    );

    // Subsequent tick on empty base does nothing and still counts alert down.
    let alert_before = sys.alert_fraction();
    let empty_frame = sys.tick(&mut base, &build, &attackers, player, 1.0); // new: DECISIONS 2026-11-23
    assert!(empty_frame.events.is_empty());
    assert!(!empty_frame.geometry_changed);
    assert!(sys.alert_fraction() < alert_before);
}

#[test]
fn breaking_support_wall_reports_collapsed_upper_wall() {
    let build = load_build();
    let cfg = load_siege();
    let mut base = BaseState::default();

    // Floor-0 wall at cell (0, 0), rot 0 -> position (0, 0, -1).
    let lower_id = base.place_part(PlacedPart {
        part: "wall".to_string(),
        cell: IVec2::ZERO,
        floor: 0,
        rot: 0,
        hp: 10.0, // new: DECISIONS 2026-11-23
        position: Vec3::new(0.0, 0.0, -1.0), // new: DECISIONS 2026-11-23
        ..Default::default()
    });
    // Floor-1 wall directly above, supported only by lower_id (no floors present).
    let upper_id = base.place_part(PlacedPart {
        part: "wall".to_string(),
        cell: IVec2::ZERO,
        floor: 1,
        rot: 0,
        hp: 150.0, // data: build_parts.json parts.wall.hp
        position: Vec3::new(0.0, 3.0, -1.0), // data: build_parts.json floorHeight
        ..Default::default()
    });

    let mut sys = SiegeSystem::new(cfg.clone());
    let player = Vec3::new(0.0, 0.0, -5.0); // new: DECISIONS 2026-11-23
    let attackers = [SiegeAttacker {
        id: 1,
        kind: "brute",
        position: Vec3::ZERO,
        chasing: true,
    }];

    let frame = sys.tick(&mut base, &build, &attackers, player, cfg.hit_interval);
    assert!(frame.geometry_changed);
    assert!(base.get(lower_id).is_none());
    assert!(base.get(upper_id).is_none());
    assert!(frame.events.contains(&SiegeEvent::Broken {
        part_id: lower_id,
        position: Vec3::new(0.0, 0.0, -1.0),
    }));
    assert!(frame.events.contains(&SiegeEvent::Collapsed {
        part_id: upper_id,
    }));
}
