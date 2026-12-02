use std::collections::HashSet;

use physics::{CharacterMover, PhysicsWorld};
use game::horse_herds::{HerdStepConfig, HorseHerds, WildHorseState};
use glam::Vec3;
use world::HerdSpot;

mod motion_rules;
mod solids;
mod spacing;
mod sync_and_flight;

fn make_spot(herd_uid: u64, center: Vec3, count: usize) -> HerdSpot {
    let mut member_offsets = Vec::with_capacity(count);
    for i in 0..count {
        let uid = herd_uid * 100 + i as u64 + 1;
        let off = Vec3::new((i as f32) * 3.0, 0.0, 0.0);
        member_offsets.push((uid, off, (i % 4) as u8));
    }
    HerdSpot { herd_uid, center, member_offsets }
}

fn flat_ground(_x: f32, _z: f32) -> f32 {
    0.0
}

fn no_block(_x: f32, _z: f32) -> bool {
    false
}

#[test]
fn horse_herd_config_loads_from_repo() {
    let cfg = HerdStepConfig::from_repo().expect("load horse_herds.json");
    assert_eq!(cfg.wander_radius_m, 18.0);
    assert_eq!(cfg.graze_min_sec, 4.0);
    assert_eq!(cfg.graze_max_sec, 9.0);
    assert_eq!(cfg.body_seconds, 15.0);
    assert_eq!(cfg.hurt_seconds, 0.5);
    assert_eq!(cfg.despawn_pad_m, 35.0);
    assert_eq!(cfg.turn_rate_deg_per_sec, 180.0);
    assert_eq!(cfg.min_spacing_m, 2.5);
}

#[test]
fn horse_herd_graze_and_wander() {
    let mut herds = HorseHerds::new(HerdStepConfig::from_repo().expect("load horse_herds.json"));
    herds.set_first_id(1 << 33);
    let spot = make_spot(10, Vec3::new(0.0, 0.0, 20.0), 3);
    herds.sync_spots(&[spot], &HashSet::new(), Vec3::new(0.0, 0.0, 80.0));
    assert_eq!(herds.horses().count(), 3);

    let mut saw_wander = false;
    let mut saw_graze = false;
    for _ in 0..120 {
        let scared = herds.step_herds(
            0.1,
            Vec3::new(0.0, 0.0, 80.0),
            false,
            false,
            0.0,
            &[],
            &flat_ground,
            &no_block, &PhysicsWorld::new(), &CharacterMover::default());
        assert!(scared.is_empty());
        for h in herds.horses() {
            if h.state == WildHorseState::Wander {
                saw_wander = true;
            }
            if h.state == WildHorseState::Graze {
                saw_graze = true;
            }
        }
    }
    assert!(saw_graze && saw_wander, "expected both graze and wander states");
}

#[test]
fn horse_herd_crouch_or_walk_close_never_scares() {
    let mut herds = HorseHerds::default();
    let spot = make_spot(20, Vec3::ZERO, 3);
    herds.sync_spots(&[spot], &HashSet::new(), Vec3::new(0.0, 0.0, 2.0));

    for _ in 0..20 {
        let scared = herds.step_herds(0.1, Vec3::new(0.0, 0.0, 2.0), true, false, 2.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
        assert!(scared.is_empty());
    }
    for _ in 0..20 {
        let scared = herds.step_herds(0.1, Vec3::new(0.0, 0.0, 2.0), false, false, 4.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
        assert!(scared.is_empty());
    }
    let scared_boost = herds.step_herds(0.1, Vec3::new(0.0, 0.0, 2.0), false, false, 6.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
    assert!(scared_boost.is_empty());
    assert!(herds.horses().all(|h| !matches!(h.state, WildHorseState::Rear | WildHorseState::Flee)));
}

#[test]
fn horse_herd_sprint_scares_whole_herd_and_rear_only_when_close() {
    let mut far_herds = HorseHerds::default();
    far_herds.sync_spots(&[make_spot(30, Vec3::ZERO, 4)], &HashSet::new(), Vec3::new(0.0, 0.0, 10.0));
    let scared = far_herds.step_herds(0.05, Vec3::new(0.0, 0.0, 10.0), false, true, 7.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
    assert_eq!(scared, vec![30]);
    assert!(far_herds.horses().all(|h| h.state == WildHorseState::Flee));

    let mut close_herds = HorseHerds::default();
    close_herds.sync_spots(&[make_spot(31, Vec3::ZERO, 3)], &HashSet::new(), Vec3::new(0.0, 0.0, 4.0));
    let scared = close_herds.step_herds(0.05, Vec3::new(0.0, 0.0, 4.0), false, true, 7.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
    assert_eq!(scared, vec![31]);
    assert!(close_herds.horses().any(|h| h.state == WildHorseState::Rear));
    for _ in 0..10 {
        close_herds.step_herds(0.1, Vec3::new(0.0, 0.0, 4.0), false, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
    }
    assert!(close_herds.horses().all(|h| h.state == WildHorseState::Flee));
}

#[test]
fn horse_herd_throttle_skips_calm_frames_and_hears_one_frame_noise() {
    let mut herds = HorseHerds::default();
    herds.sync_spots(&[make_spot(40, Vec3::new(0.0, 0.0, 120.0), 3)], &HashSet::new(), Vec3::ZERO);

    // Advance in 0.25 s steps until at least one horse enters Wander, then verify intermediate 0.05 s frames skip.
    for _ in 0..40 {
        if herds.horses().any(|h| h.state == WildHorseState::Wander) {
            break;
        }
        herds.step_herds(0.25, Vec3::ZERO, false, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
    }
    let before: Vec<Vec3> = herds.horses().map(|h| h.position).collect();
    for _ in 0..4 {
        herds.step_herds(0.05, Vec3::ZERO, false, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
    }
    let mid: Vec<Vec3> = herds.horses().map(|h| h.position).collect();
    assert_eq!(before, mid, "calm herd at 120 m must skip intermediate frames before 0.25 s");

    // One-frame loud noise on throttled calm herd must scare immediately.
    let scared = herds.step_herds(0.05, Vec3::ZERO, false, false, 0.0, &[(Vec3::ZERO, 130.0)], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
    assert_eq!(scared, vec![40], "throttled herd must still hear one-frame noise");
    assert!(herds.horses().all(|h| h.state == WildHorseState::Flee));
}

#[test]
fn horse_herd_flee_never_enters_blocked_strip() {
    let mut herds = HorseHerds::default();
    herds.sync_spots(&[make_spot(50, Vec3::new(0.0, 0.0, -2.0), 3)], &HashSet::new(), Vec3::new(0.0, 0.0, 20.0));
    let blocked_strip = |_x: f32, z: f32| (-12.0..=-5.0).contains(&z);
    herds.spook_herd(50, Vec3::new(0.0, 0.0, 20.0));

    for _ in 0..80 {
        herds.step_herds(0.05, Vec3::new(0.0, 0.0, 20.0), false, false, 0.0, &[], &flat_ground, &blocked_strip, &PhysicsWorld::new(), &CharacterMover::default());
        for h in herds.horses() {
            assert!(!blocked_strip(h.position.x, h.position.z), "horse entered blocked strip at {}", h.position);
        }
    }
}

#[test]
fn horse_herd_calm_hold_and_take_and_killed_skip() {
    let mut herds = HorseHerds::default();
    let spot = make_spot(60, Vec3::ZERO, 3);
    herds.sync_spots(std::slice::from_ref(&spot), &HashSet::new(), Vec3::ZERO);

    let ids: Vec<u64> = herds.horses().map(|h| h.id).collect();
    let hold_id = ids[0];
    let hit_id = ids[1];

    herds.set_calm_hold(hold_id, true);
    let pos0 = herds.horses().find(|h| h.id == hold_id).unwrap().position;
    for _ in 0..100 {
        herds.step_herds(0.1, Vec3::new(0.0, 0.0, 2.0), true, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
    }
    let pos10 = herds.horses().find(|h| h.id == hold_id).unwrap().position;
    assert_eq!(pos0, pos10, "calm_hold must keep horse still for 10 s");

    assert!(!herds.hit_wild(hit_id, 40.0, Vec3::new(0.0, 0.0, 20.0)));
    assert_eq!(herds.horses().find(|h| h.id == hit_id).unwrap().clip, "hurt");
    assert!(!herds.horses().find(|h| h.id == hold_id).unwrap().calm_hold);
    assert_eq!(herds.horses().find(|h| h.id == hold_id).unwrap().state, WildHorseState::Flee);

    assert!(herds.hit_wild(hit_id, 100.0, Vec3::new(0.0, 0.0, 20.0)));
    assert_eq!(herds.horses().find(|h| h.id == hit_id).unwrap().state, WildHorseState::Dead);
    assert_eq!(herds.horses().find(|h| h.id == hit_id).unwrap().clip, "die");

    let taken = herds.take(hold_id).expect("take horse");
    let mut skip = HashSet::new();
    skip.insert(taken.wild_uid);

    // Move far away (> active + despawnPad) so herd despawns, then return.
    herds.sync_spots(&[], &skip, Vec3::new(0.0, 0.0, 500.0));
    assert_eq!(herds.horses().count(), 0);
    herds.sync_spots(&[spot], &skip, Vec3::ZERO);
    assert_eq!(herds.horses().count(), 1, "killed and tamed horses must not respawn");
}

#[test]
fn horse_herd_boxed_in_stops_and_quiet_or_far_noise_does_not_scare() {
    let mut herds = HorseHerds::default();
    herds.sync_spots(&[make_spot(70, Vec3::ZERO, 3)], &HashSet::new(), Vec3::new(0.0, 0.0, 40.0));

    let scared = herds.step_herds(
        0.1,
        Vec3::new(0.0, 0.0, 40.0),
        false,
        false,
        0.0,
        &[(Vec3::ZERO, 8.0), (Vec3::new(50.0, 0.0, 0.0), 30.0)],
        &flat_ground,
        &no_block,
        &PhysicsWorld::new(),
        &CharacterMover::default(),
    );
    assert!(scared.is_empty());

    let far_pos = Vec3::new(0.0, 0.0, 250.0);
    let scared_far = herds.step_herds(0.1, far_pos, false, false, 0.0, &[(Vec3::ZERO, 20.0)], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
    assert!(scared_far.is_empty());

    let boxed = |x: f32, z: f32| x.abs() > 1.0 || z.abs() > 1.0;
    let mut box_herds = HorseHerds::default();
    box_herds.sync_spots(
        &[HerdSpot { herd_uid: 71, center: Vec3::ZERO, member_offsets: vec![(7101, Vec3::ZERO, 0)] }],
        &HashSet::new(),
        Vec3::new(0.0, 0.0, 10.0),
    );
    box_herds.spook_herd(71, Vec3::new(0.0, 0.0, 10.0));
    box_herds.step_herds(0.1, Vec3::new(0.0, 0.0, 10.0), false, false, 0.0, &[], &flat_ground, &boxed, &PhysicsWorld::new(), &CharacterMover::default());
    let h = box_herds.horses().next().unwrap();
    assert_eq!(h.position, Vec3::ZERO);
    assert_eq!(h.speed, 0.0);
}

