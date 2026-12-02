//! Calm/fleeing throttling, turn-rate limits and the speed limit.

use std::collections::HashSet;
use std::f32::consts::{PI, TAU};

use physics::{CharacterMover, PhysicsWorld};
use game::horse_herds::{HerdStepConfig, HorseHerds, turn_towards};
use glam::Vec3;
use world::HerdSpot;

use super::{flat_ground, make_spot, no_block};

#[test]
fn horse_herd_b3_fleeing_at_120m_steps_every_frame() {
    let mut herds = HorseHerds::default();
    herds.sync_spots(&[make_spot(301, Vec3::new(0.0, 0.0, 120.0), 3)], &HashSet::new(), Vec3::ZERO);
    herds.spook_herd(301, Vec3::ZERO);
    let dt = 0.05f32;
    let max_step = herds.config.gallop_speed_mps * dt * 1.05;
    let mut prev: Vec<Vec3> = herds.horses().map(|h| h.position).collect();
    for frame in 0..30 {
        herds.step_herds(dt, Vec3::ZERO, false, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
        let curr: Vec<Vec3> = herds.horses().map(|h| h.position).collect();
        for (p0, p1) in prev.iter().zip(&curr) {
            let moved = Vec3::new(p1.x - p0.x, 0.0, p1.z - p0.z).length();
            assert!(moved <= max_step, "frame {frame}: fleeing horse at 120 m jumped {moved:.3} m > {max_step:.3} m");
        }
        prev = curr;
    }
}

#[test]
fn horse_herd_b4_turn_towards_wrap_and_scared_rate_limit() {
    let pos_wrap = turn_towards(3.0, -3.0, 0.1);
    assert!((pos_wrap - 3.1).abs() < 1e-4, "expected 3.1 across +PI, got {pos_wrap}");
    let neg_wrap = turn_towards(-3.0, 3.0, 0.1);
    assert!((neg_wrap - (-3.1)).abs() < 1e-4, "expected -3.1 across -PI, got {neg_wrap}");
    let reached = turn_towards(3.0, -3.0, 0.5);
    assert!((reached - (-3.0)).abs() < 1e-4, "expected -3.0, got {reached}");

    let cfg = HerdStepConfig::from_repo().expect("load horse_herds.json");
    let mut herds = HorseHerds::new(cfg.clone());
    herds.sync_spots(
        &[HerdSpot { herd_uid: 401, center: Vec3::ZERO, member_offsets: vec![(40101, Vec3::ZERO, 0)] }],
        &HashSet::new(),
        Vec3::new(0.0, 0.0, -20.0),
    );
    let dt = 0.05f32;
    let max_turn_rad = cfg.turn_rate_deg_per_sec.to_radians() * dt + 1e-4;
    let mut prev_yaw = herds.horses().next().unwrap().yaw;
    herds.spook_herd(401, Vec3::new(0.0, 0.0, -20.0));
    let yaw_after_spook = herds.horses().next().unwrap().yaw;
    let d0 = ((yaw_after_spook - prev_yaw + PI).rem_euclid(TAU) - PI).abs();
    assert!(d0 <= max_turn_rad, "spook_herd snapped yaw by {:.1} deg", d0.to_degrees());
    prev_yaw = yaw_after_spook;
    for _ in 0..30 {
        herds.step_herds(dt, Vec3::new(0.0, 0.0, -20.0), false, false, 0.0, &[], &flat_ground, &no_block, &PhysicsWorld::new(), &CharacterMover::default());
        let yaw = herds.horses().next().unwrap().yaw;
        let d = ((yaw - prev_yaw + PI).rem_euclid(TAU) - PI).abs();
        assert!(d <= max_turn_rad, "turned {:.1} deg > limit in one frame", d.to_degrees());
        prev_yaw = yaw;
    }
}

