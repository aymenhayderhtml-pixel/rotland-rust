//! Herd-mate spacing: calm, flight, blocked edges, and the per-frame speed limit.

use std::collections::HashSet;

use physics::{CharacterMover, PhysicsWorld};
use game::horse_herds::{HerdStepConfig, HorseHerds};
use glam::Vec3;
use world::HerdSpot;

use super::{flat_ground, no_block};

#[test]
fn horse_herd_b5_no_overlap_during_calm_flight_and_blocked_edge() {
    let cfg = HerdStepConfig::from_repo().expect("load horse_herds.json");
    let min_spacing = cfg.min_spacing_m;
    let mut herds = HorseHerds::new(cfg);
    let spot = HerdSpot {
        herd_uid: 501,
        center: Vec3::ZERO,
        member_offsets: vec![
            (50101, Vec3::new(0.0, 0.0, 0.0), 0),
            (50102, Vec3::new(3.0, 0.0, 0.0), 1),
            (50103, Vec3::new(-3.0, 0.0, 0.0), 2),
            (50104, Vec3::new(0.0, 0.0, 3.0), 3),
            (50105, Vec3::new(0.0, 0.0, -3.0), 0),
        ],
    };
    herds.sync_spots(&[spot], &HashSet::new(), Vec3::new(0.0, 0.0, 50.0));
    let start: Vec<_> = herds.horses().collect();
    for i in 0..start.len() {
        for j in (i + 1)..start.len() {
            let d = Vec3::new(start[i].position.x - start[j].position.x, 0.0, start[i].position.z - start[j].position.z).length();
            assert!(d >= min_spacing - 1e-3, "start: horses {i},{j} closer than {min_spacing} ({d:.3})");
        }
    }
    for step in 0..1200 {
        herds.step_herds(0.1, Vec3::new(0.0, 0.0, 50.0), false, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
        let hs: Vec<_> = herds.horses().collect();
        for i in 0..hs.len() {
            for j in (i + 1)..hs.len() {
                let d = Vec3::new(hs[i].position.x - hs[j].position.x, 0.0, hs[i].position.z - hs[j].position.z).length();
                assert!(d >= min_spacing - 1e-3, "calm step {step}: horses {i},{j} overlap {d:.3} < {min_spacing}");
            }
        }
    }
    herds.spook_herd(501, Vec3::new(0.0, 0.0, 15.0));
    for step in 0..150 {
        herds.step_herds(0.05, Vec3::new(0.0, 0.0, 15.0), false, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
        let hs: Vec<_> = herds.horses().collect();
        for i in 0..hs.len() {
            for j in (i + 1)..hs.len() {
                let d = Vec3::new(hs[i].position.x - hs[j].position.x, 0.0, hs[i].position.z - hs[j].position.z).length();
                assert!(d >= min_spacing - 1e-3, "flight step {step}: horses {i},{j} overlap {d:.3} < {min_spacing}");
            }
        }
    }

    // Separation near a blocked wall must not push any horse into blocked.
    let wall = |_x: f32, z: f32| z <= -1.0;
    let mut wall_herds = HorseHerds::new(HerdStepConfig::from_repo().expect("load horse_herds.json"));
    wall_herds.sync_spots(
        &[HerdSpot {
            herd_uid: 502,
            center: Vec3::ZERO,
            member_offsets: vec![(50201, Vec3::new(0.0, 0.0, -0.5), 0), (50202, Vec3::new(0.0, 0.0, 0.2), 1)],
        }],
        &HashSet::new(),
        Vec3::new(0.0, 0.0, 30.0),
    );
    wall_herds.step_herds(0.1, Vec3::new(0.0, 0.0, 30.0), false, false, 0.0, &[], &flat_ground, &wall, &PhysicsWorld::new(), &CharacterMover::default());
    for h in wall_herds.horses() {
        assert!(!wall(h.position.x, h.position.z), "separation pushed horse into blocked wall at {}", h.position);
    }
}

#[test]
fn horse_herd_b5b_tight_flight_keeps_speed_limit_and_spacing() {
    // Five horses start at the minimum spacing, facing different ways, and are scared from close by.
    // Spacing pushes must never add to a frame's move beyond gallopSpeedMps x dt.
    let cfg = HerdStepConfig::from_repo().expect("load horse_herds.json");
    let min_spacing = cfg.min_spacing_m;
    let gallop = cfg.gallop_speed_mps;
    let spot = HerdSpot {
        herd_uid: 503,
        center: Vec3::ZERO,
        member_offsets: vec![
            (50301, Vec3::new(0.0, 0.0, 0.0), 0),
            (50302, Vec3::new(min_spacing, 0.0, 0.0), 1),
            (50303, Vec3::new(-min_spacing, 0.0, 0.0), 2),
            (50304, Vec3::new(0.0, 0.0, min_spacing), 3),
            (50305, Vec3::new(0.0, 0.0, -min_spacing), 0),
        ],
    };
    let player = Vec3::new(0.0, 0.0, -30.0);
    let mut herds = HorseHerds::new(cfg);
    herds.sync_spots(&[spot], &HashSet::new(), player);
    herds.spook_herd(503, Vec3::new(0.5, 0.0, 0.5));
    let dt = 0.05f32;
    let max_step = gallop * dt * 1.05;
    for frame in 0..200 {
        let before: Vec<Vec3> = herds.horses().map(|h| h.position).collect();
        herds.step_herds(dt, player, false, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
        let after: Vec<Vec3> = herds.horses().map(|h| h.position).collect();
        assert_eq!(before.len(), after.len());
        for (i, (p0, p1)) in before.iter().zip(&after).enumerate() {
            let moved = Vec3::new(p1.x - p0.x, 0.0, p1.z - p0.z).length();
            assert!(moved <= max_step, "frame {frame}: horse {i} moved {moved:.3} m > {max_step:.3} m");
        }
        let hs: Vec<_> = herds.horses().collect();
        for i in 0..hs.len() {
            for j in (i + 1)..hs.len() {
                let d = Vec3::new(hs[i].position.x - hs[j].position.x, 0.0, hs[i].position.z - hs[j].position.z).length();
                assert!(d >= min_spacing - 1e-3, "frame {frame}: horses {i},{j} closer than {min_spacing} ({d:.3})");
            }
        }
    }
}
