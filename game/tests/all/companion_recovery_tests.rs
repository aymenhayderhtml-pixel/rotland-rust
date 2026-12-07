//! companion recovery tests.

use crate::companion_tests_common::*;

#[test]
fn downed_stops_acting_excluded_from_targets_recovers_on_morning_and_saved_health_never_zero() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg.clone());
    let hired = [make_recruit("m1", "Mark", RecruitRole::Fighter, RecruitOrder::Follow)];
    let camp = Vec3::new(2.0, 0.0, 2.0); // new: DECISIONS 2026-11-23
    squad.sync(&hired, camp);

    let mut events = Vec::new();
    let mut live_targets = Vec::new();
    squad.targets(&mut live_targets);
    assert_eq!(live_targets.len(), 1);

    // Lethal damage downs the teammate instead of killing it.
    squad.damage("m1", 999.0, &mut events); // new: DECISIONS 2026-11-23
    assert_eq!(
        events,
        vec![CompanionEvent::Downed {
            companion: "m1".to_string()
        }]
    );
    assert_eq!(draw_for(&squad, "m1").anim, CompanionAnim::Downed);
    assert!(squad.saved_health("m1").unwrap() >= 1);

    // Downed teammate is excluded from zombie targets and does not move or fight.
    squad.targets(&mut live_targets);
    assert!(live_targets.is_empty());

    let downed_pos = draw_for(&squad, "m1").position;
    let world = CompanionWorld {
        player: Vec3::new(15.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        player_forward: Vec3::new(1.0, 0.0, 0.0),
        camp,
        zombies: &[CompanionTarget {
            id: 1,
            position: downed_pos + Vec3::new(0.5, 0.0, 0.0), // new: DECISIONS 2026-11-23
        }],
    };
    events.clear();
    squad.tick(&world, &mut free_move, 0.1, &mut events); // new: DECISIONS 2026-11-23
    assert!(events.is_empty());
    assert_eq!(draw_for(&squad, "m1").position, downed_pos);

    // Next morning recovers at camp with recoverHealthFraction health.
    squad.on_morning(camp, &mut events);
    assert_eq!(
        events,
        vec![CompanionEvent::Recovered {
            companion: "m1".to_string()
        }]
    );
    let recovered = draw_for(&squad, "m1");
    assert_eq!(recovered.anim, CompanionAnim::Idle);
    assert!((recovered.health_fraction - cfg.recover_health_fraction).abs() < 1e-4);
    assert_eq!(squad.saved_health("m1"), Some(50)); // data: companions.json recoverHealthFraction
    squad.targets(&mut live_targets);
    assert_eq!(live_targets.len(), 1);
}

#[test]
fn vanished_target_is_handled_safely() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [make_recruit("f1", "Mark", RecruitRole::Fighter, RecruitOrder::Follow)];
    squad.sync(&hired, Vec3::ZERO);

    let zombies = [CompanionTarget {
        id: 42,
        position: Vec3::new(4.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
    }];
    let w_with = CompanionWorld {
        player: Vec3::ZERO,
        player_forward: Vec3::new(1.0, 0.0, 0.0),
        camp: Vec3::ZERO,
        zombies: &zombies,
    };
    let mut events = Vec::new();
    squad.tick(&w_with, &mut free_move, 0.05, &mut events); // new: DECISIONS 2026-11-23

    // Zombie disappears before companion arrives.
    let w_empty = CompanionWorld {
        player: Vec3::ZERO,
        player_forward: Vec3::new(1.0, 0.0, 0.0),
        camp: Vec3::ZERO,
        zombies: &[],
    };
    events.clear();
    for _ in 0..20 {
        squad.tick(&w_empty, &mut free_move, 0.05, &mut events); // new: DECISIONS 2026-11-23
    }
    assert!(events.is_empty());
    let d = draw_for(&squad, "f1");
    assert!(d.position.is_finite());
    assert!(d.yaw.is_finite());
}

#[test]
fn identical_positions_and_dt_range_produce_no_nan() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg);
    let hired = [
        make_recruit("m1", "Mark", RecruitRole::Fighter, RecruitOrder::Follow),
        make_recruit("m2", "Sarah", RecruitRole::Scavenger, RecruitOrder::Follow),
        make_recruit("m3", "Elena", RecruitRole::Guard, RecruitOrder::Guard),
    ];
    squad.sync(&hired, Vec3::ZERO);

    // Force every companion onto Vec3::ZERO first to create exact overlap with player and zombie.
    let zombie = [CompanionTarget {
        id: 1,
        position: Vec3::ZERO,
    }];
    let world = CompanionWorld {
        player: Vec3::ZERO,
        player_forward: Vec3::ZERO,
        camp: Vec3::ZERO,
        zombies: &zombie,
    };
    let mut events = Vec::new();
    squad.tick(&world, &mut |_, _| Vec3::ZERO, 0.016, &mut events); // new: DECISIONS 2026-11-23

    for dt in [0.001_f32, 0.016, 0.05, 0.1] {
        // new: DECISIONS 2026-11-23
        for _ in 0..10 {
            squad.tick(&world, &mut free_move, dt, &mut events);
            for d in squad.draws() {
                assert!(d.position.is_finite(), "non-finite position at dt={dt}");
                assert!(d.yaw.is_finite(), "non-finite yaw at dt={dt}");
                assert!(
                    d.health_fraction.is_finite(),
                    "non-finite health_fraction at dt={dt}"
                );
            }
        }
    }

    // Verify set_health and passive healing stay finite and bounded.
    squad.set_health("m1", 50); // new: DECISIONS 2026-11-23
    assert_eq!(squad.saved_health("m1"), Some(50));
}
