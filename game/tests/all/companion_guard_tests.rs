//! companion guard tests.

use crate::companion_tests_common::*;

#[test]
fn guard_stays_within_leash() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg.clone());
    let hired = [make_recruit("g1", "Elena", RecruitRole::Guard, RecruitOrder::Guard)];
    let camp = Vec3::ZERO;
    squad.sync(&hired, camp);

    let mut events = Vec::new();
    let dt = 0.05; // new: DECISIONS 2026-11-23

    // Zombie starts inside guardRadius (14m) so guard engages.
    let near_z = [CompanionTarget {
        id: 1,
        position: Vec3::new(12.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
    }];
    let w1 = CompanionWorld {
        player: Vec3::new(-10.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        player_forward: Vec3::new(0.0, 0.0, -1.0),
        camp,
        zombies: &near_z,
    };
    for _ in 0..40 {
        squad.tick(&w1, &mut free_move, dt, &mut events);
    }

    // Now kite the zombie beyond guardLeash (20m): guard must never leave guardLeash.
    let far_z = [CompanionTarget {
        id: 1,
        position: Vec3::new(28.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
    }];
    let w2 = CompanionWorld {
        player: Vec3::new(-10.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        player_forward: Vec3::new(0.0, 0.0, -1.0),
        camp,
        zombies: &far_z,
    };
    for _ in 0..120 {
        squad.tick(&w2, &mut free_move, dt, &mut events);
        let d = draw_for(&squad, "g1");
        let dist_from_camp = d.position.distance(camp);
        assert!(
            dist_from_camp <= cfg.guard_leash + 1e-3,
            "guard exceeded leash: {dist_from_camp} > {}",
            cfg.guard_leash
        );
    }
}

#[test]
fn stay_does_not_wander_and_only_defends_in_attack_range() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg.clone());
    let hired = [make_recruit("s1", "Mark", RecruitRole::Fighter, RecruitOrder::Stay)];
    squad.sync(&hired, Vec3::ZERO);

    let start_pos = draw_for(&squad, "s1").position;
    let far_zombie = [CompanionTarget {
        id: 1,
        position: start_pos + Vec3::new(5.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
    }];
    let world = CompanionWorld {
        player: Vec3::new(20.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        player_forward: Vec3::new(0.0, 0.0, -1.0),
        camp: Vec3::ZERO,
        zombies: &far_zombie,
    };
    let mut events = Vec::new();
    let dt = 0.05; // new: DECISIONS 2026-11-23
    for _ in 0..100 {
        squad.tick(&world, &mut free_move, dt, &mut events);
    }

    let d = draw_for(&squad, "s1");
    assert!(d.position.distance(start_pos) < 1e-3);
    assert_eq!(d.anim, CompanionAnim::Idle);
    assert!(events.is_empty());
}
