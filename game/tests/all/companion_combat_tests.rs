//! companion combat tests.

use crate::companion_tests_common::*;

#[test]
fn fighter_attacks_after_arriving_in_range_and_respects_cooldown() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg.clone());
    let hired = [make_recruit("f1", "Mark", RecruitRole::Fighter, RecruitOrder::Follow)];
    squad.sync(&hired, Vec3::ZERO);

    let start_pos = draw_for(&squad, "f1").position;
    // Place zombie 5m away (outside attackRange 1.7, inside fightRange 11).
    let zombies = [CompanionTarget {
        id: 7,
        position: start_pos + Vec3::new(5.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
    }];
    let world = CompanionWorld {
        player: Vec3::ZERO,
        player_forward: Vec3::new(1.0, 0.0, 0.0),
        camp: Vec3::ZERO,
        zombies: &zombies,
    };

    let mut events = Vec::new();
    let mut hit_times = Vec::new();
    let dt = 0.05; // new: DECISIONS 2026-11-23
    for step in 1..=80 {
        events.clear();
        squad.tick(&world, &mut free_move, dt, &mut events);
        for ev in &events {
            if let CompanionEvent::Hit {
                companion,
                zombie_id,
                damage,
            } = ev
            {
                assert_eq!(companion, "f1");
                assert_eq!(*zombie_id, 7);
                assert!((*damage - cfg.damage[&RecruitRole::Fighter]).abs() < 1e-4);
                let dist = draw_for(&squad, "f1").position.distance(zombies[0].position);
                assert!(dist <= cfg.attack_range + 0.05);
                hit_times.push(step as f32 * dt);
            }
        }
    }

    assert!(hit_times.len() >= 2, "fighter should land multiple hits");
    assert!(
        hit_times[0] > 0.5, // new: DECISIONS 2026-11-23
        "first hit must wait until fighter reaches attackRange, happened at {}",
        hit_times[0]
    );
    let interval = hit_times[1] - hit_times[0];
    assert!(
        interval >= cfg.attack_cooldown - dt,
        "hits must respect attackCooldown ({}), got {interval}",
        cfg.attack_cooldown
    );
}

#[test]
fn scavenger_backs_away_toward_player_when_zombie_approaches() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg.clone());
    let hired = [make_recruit("sc1", "Sarah", RecruitRole::Scavenger, RecruitOrder::Follow)];
    squad.sync(&hired, Vec3::new(5.0, 0.0, 0.0)); // new: DECISIONS 2026-11-23

    let start_pos = draw_for(&squad, "sc1").position;
    let player = Vec3::ZERO;
    let zombies = [CompanionTarget {
        id: 3,
        position: start_pos + Vec3::new(2.5, 0.0, 0.0), // new: DECISIONS 2026-11-23
    }];
    let world = CompanionWorld {
        player,
        player_forward: Vec3::new(1.0, 0.0, 0.0),
        camp: Vec3::ZERO,
        zombies: &zombies,
    };

    let mut events = Vec::new();
    let dt = 0.05; // new: DECISIONS 2026-11-23
    for _ in 0..25 {
        squad.tick(&world, &mut free_move, dt, &mut events);
    }

    let end_pos = draw_for(&squad, "sc1").position;
    assert!(
        end_pos.distance(zombies[0].position) > start_pos.distance(zombies[0].position),
        "scavenger should back away from zombie"
    );
    assert!(
        end_pos.distance(player) < start_pos.distance(player),
        "scavenger should retreat toward player"
    );
    assert!(events.is_empty(), "non-cornered scavenger should not attack");
}
