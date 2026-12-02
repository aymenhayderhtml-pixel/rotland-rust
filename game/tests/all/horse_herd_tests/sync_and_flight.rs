//! Herd sync (listed, far, tamed and fled herds) and one-direction flight tests.

use std::collections::HashSet;
use std::f32::consts::{PI, TAU};

use physics::{CharacterMover, PhysicsWorld};
use game::horse_herds::{HerdStepConfig, HorseHerds};
use glam::Vec3;
use world::HerdSpot;

use super::{flat_ground, make_spot, no_block};

#[test]
fn horse_herd_b1_vanishing_herd_stays_near_player() {
    let cfg = HerdStepConfig::from_repo().expect("load horse_herds.json");
    let mut herds = HorseHerds::new(cfg.clone());
    let spot = make_spot(101, Vec3::ZERO, 3);
    herds.sync_spots(std::slice::from_ref(&spot), &HashSet::new(), Vec3::ZERO);

    // Flee ~150 m away from spot, player following beside herd.
    herds.spook_herd(101, Vec3::new(0.0, 0.0, -20.0));
    for _ in 0..180 {
        let center = herds.horses().next().unwrap().position;
        herds.step_herds(0.1, center + Vec3::new(10.0, 0.0, 0.0), false, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
    }
    let fled_pos: Vec<Vec3> = herds.horses().map(|h| h.position).collect();
    let player_beside = fled_pos[0] + Vec3::new(10.0, 0.0, 0.0);

    // Spot is out of list, but herd is beside player -> kept, never vanished.
    herds.sync_spots(&[], &HashSet::new(), player_beside);
    assert_eq!(herds.horses().count(), 3);

    // Spot still listed while herd is far from spot -> not duplicated or moved back.
    herds.sync_spots(std::slice::from_ref(&spot), &HashSet::new(), player_beside);
    assert_eq!(herds.horses().count(), 3);
    let after_listed: Vec<Vec3> = herds.horses().map(|h| h.position).collect();
    assert_eq!(after_listed, fled_pos);

    // Herd between active_radius (180) and active_radius + despawn_pad (215) still steps (not frozen).
    let edge_player = fled_pos[0] + Vec3::new(0.0, 0.0, cfg.active_radius_m + 10.0);
    herds.sync_spots(&[], &HashSet::new(), edge_player);
    assert_eq!(herds.horses().count(), 3);
    herds.spook_herd(101, edge_player);
    let edge_p0 = herds.horses().next().unwrap().position;
    herds.step_herds(0.25, edge_player, false, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
    let edge_p1 = herds.horses().next().unwrap().position;
    assert_ne!(edge_p0, edge_p1, "kept herd in active+despawn band must step");

    // Skipped (tamed) uid is removed immediately.
    let mut skip = HashSet::new();
    skip.insert(herds.horses().next().unwrap().wild_uid);
    herds.sync_spots(&[], &skip, edge_player);
    assert_eq!(herds.horses().count(), 2);

    // Far away (> active + despawnPad) and not listed -> removed.
    herds.sync_spots(&[], &skip, Vec3::new(0.0, 0.0, 1000.0));
    assert_eq!(herds.horses().count(), 0);
}

#[test]
fn horse_herd_b2_scattering_threat_at_center_and_edge() {
    for (herd_uid, threat) in [(201u64, Vec3::ZERO), (202u64, Vec3::new(3.0, 0.0, 0.0))] {
        let mut herds = HorseHerds::default();
        let spot = HerdSpot {
            herd_uid,
            center: Vec3::ZERO,
            member_offsets: vec![
                (herd_uid * 10 + 1, Vec3::new(3.0, 0.0, 0.0), 0),
                (herd_uid * 10 + 2, Vec3::new(-3.0, 0.0, 0.0), 1),
                (herd_uid * 10 + 3, Vec3::new(0.0, 0.0, 3.0), 2),
                (herd_uid * 10 + 4, Vec3::new(0.0, 0.0, -3.0), 3),
            ],
        };
        herds.sync_spots(&[spot], &HashSet::new(), threat);
        herds.spook_herd(herd_uid, threat);
        for _ in 0..140 {
            herds.step_herds(0.05, threat, false, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
        }
        let hs: Vec<_> = herds.horses().collect();
        for i in 0..hs.len() {
            for j in (i + 1)..hs.len() {
                let d = Vec3::new(hs[i].position.x - hs[j].position.x, 0.0, hs[i].position.z - hs[j].position.z).length();
                assert!(d <= 25.0, "herd {herd_uid} horses {i},{j} spread {d:.1} m > 25 m");
                let dyaw = ((hs[i].yaw - hs[j].yaw + PI).rem_euclid(TAU) - PI).abs();
                assert!(dyaw.to_degrees() <= 30.0, "herd {herd_uid} dir diff {:.1} deg > 30 deg", dyaw.to_degrees());
            }
        }
    }
}

