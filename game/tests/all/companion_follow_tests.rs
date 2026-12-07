//! companion follow tests.

use crate::companion_tests_common::*;

#[test]
fn companions_json_loads_with_expected_keys() {
    let cfg = load_cfg();
    assert!((cfg.walk_speed - 2.4).abs() < 1e-4); // data: companions.json walkSpeed
    assert!((cfg.run_speed - 4.6).abs() < 1e-4); // data: companions.json runSpeed
    assert!((cfg.teleport_distance - 45.0).abs() < 1e-4); // data: companions.json teleportDistance
    assert!((cfg.guard_leash - 20.0).abs() < 1e-4); // data: companions.json guardLeash
    assert!((cfg.damage[&RecruitRole::Fighter] - 22.0).abs() < 1e-4); // data: companions.json damage.fighter
    assert!((cfg.damage_taken_multiplier[&RecruitRole::Guard] - 0.7).abs() < 1e-4); // data: companions.json damageTakenMultiplier.guard
}

#[test]
fn follow_reaches_spot_and_stops() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg.clone());
    let hired = [make_recruit("m1", "Mark", RecruitRole::Fighter, RecruitOrder::Follow)];
    squad.sync(&hired, Vec3::ZERO);

    let world = CompanionWorld {
        player: Vec3::new(0.0, 0.0, -5.0), // new: DECISIONS 2026-11-23
        player_forward: Vec3::new(0.0, 0.0, -1.0),
        camp: Vec3::ZERO,
        zombies: &[],
    };
    let mut events = Vec::new();
    let dt = 0.05; // new: DECISIONS 2026-11-23
    for _ in 0..120 {
        squad.tick(&world, &mut free_move, dt, &mut events);
    }

    let d = draw_for(&squad, "m1");
    let expected_spot = Vec3::new(cfg.follow_distance, 0.0, -5.0 + cfg.follow_distance * 0.3); // beside the player
    assert!(
        d.position.distance(expected_spot) < 0.35, // new: DECISIONS 2026-11-23
        "expected companion near {expected_spot:?}, got {:?}",
        d.position
    );
    assert_eq!(d.anim, CompanionAnim::Idle);
}

#[test]
fn two_followers_get_different_spots() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg.clone());
    let hired = [
        make_recruit("m1", "Mark", RecruitRole::Fighter, RecruitOrder::Follow),
        make_recruit("m2", "Elena", RecruitRole::Guard, RecruitOrder::Follow),
    ];
    squad.sync(&hired, Vec3::ZERO);

    let world = CompanionWorld {
        player: Vec3::new(0.0, 0.0, -4.0), // new: DECISIONS 2026-11-23
        player_forward: Vec3::new(0.0, 0.0, -1.0),
        camp: Vec3::ZERO,
        zombies: &[],
    };
    let mut events = Vec::new();
    let dt = 0.05; // new: DECISIONS 2026-11-23
    for _ in 0..120 {
        squad.tick(&world, &mut free_move, dt, &mut events);
    }

    let d1 = draw_for(&squad, "m1");
    let d2 = draw_for(&squad, "m2");
    let sep = d1.position.distance(d2.position);
    assert!(
        sep >= cfg.follow_spread * 0.75, // new: DECISIONS 2026-11-23
        "two followers should not stack; separation was {sep}"
    );
    assert_eq!(d1.anim, CompanionAnim::Idle);
    assert_eq!(d2.anim, CompanionAnim::Idle);
}

#[test]
fn follower_runs_when_far_and_teleports_when_very_far_out_of_view() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg.clone());
    let hired = [make_recruit("m1", "Mark", RecruitRole::Fighter, RecruitOrder::Follow)];
    squad.sync(&hired, Vec3::ZERO);

    let mut events = Vec::new();
    // Far (> runDistance = 7) but below teleportDistance: must run.
    let mid_world = CompanionWorld {
        player: Vec3::new(20.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        player_forward: Vec3::new(1.0, 0.0, 0.0),
        camp: Vec3::ZERO,
        zombies: &[],
    };
    let before = draw_for(&squad, "m1").position;
    let dt = 0.1; // new: DECISIONS 2026-11-23
    squad.tick(&mid_world, &mut free_move, dt, &mut events);
    let after = draw_for(&squad, "m1");
    assert_eq!(after.anim, CompanionAnim::Run);
    let moved = after.position.distance(before);
    assert!(
        moved > cfg.walk_speed * dt * 1.2, // new: DECISIONS 2026-11-23
        "expected running speed, moved {moved}"
    );

    // Very far (> teleportDistance = 45) and behind player's view direction: must teleport near player.
    let far_player = Vec3::new(100.0, 0.0, 0.0); // new: DECISIONS 2026-11-23
    let far_world = CompanionWorld {
        player: far_player,
        player_forward: Vec3::new(1.0, 0.0, 0.0),
        camp: Vec3::ZERO,
        zombies: &[],
    };
    squad.tick(&far_world, &mut free_move, dt, &mut events);
    let teleported = draw_for(&squad, "m1");
    assert!(
        teleported.position.distance(far_player) < cfg.run_distance,
        "companion should teleport near player, got {:?}",
        teleported.position
    );
}

#[test]
fn sync_adds_removes_and_updates_orders() {
    let cfg = load_cfg();
    let mut squad = CompanionSquad::new(cfg);
    let mut r1 = make_recruit("r1", "Mark", RecruitRole::Fighter, RecruitOrder::Stay);
    let r2 = make_recruit("r2", "Sarah", RecruitRole::Scavenger, RecruitOrder::Follow);

    squad.sync(&[r1.clone(), r2], Vec3::ZERO);
    assert_eq!(squad.draws().count(), 2);

    // Dismiss r2 and switch r1 from Stay to Follow.
    r1.state = RecruitState::FollowingPlayer;
    squad.sync(&[r1], Vec3::ZERO);
    assert_eq!(squad.draws().count(), 1);
    assert_eq!(draw_for(&squad, "r1").id, "r1");

    // Verify r1 now follows the player instead of staying at camp.
    let world = CompanionWorld {
        player: Vec3::new(12.0, 0.0, 0.0), // new: DECISIONS 2026-11-23
        player_forward: Vec3::new(1.0, 0.0, 0.0),
        camp: Vec3::ZERO,
        zombies: &[],
    };
    let before = draw_for(&squad, "r1").position;
    let mut events = Vec::new();
    squad.tick(&world, &mut free_move, 0.1, &mut events); // new: DECISIONS 2026-11-23
    assert!(draw_for(&squad, "r1").position.x > before.x);
}
