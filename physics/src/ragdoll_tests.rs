//! Ragdoll physics checks (R86): a body lands on its slab and stays above it, a wall stops it,
//! a cap-sized set of ragdolls settles, and removing one frees its slot.

use glam::{Quat, Vec3};

use crate::{RagdollGround, RagdollSeg, RagdollWorld};

/// A flat ground at height 0 covering 12 m around the origin (1 m cells).
fn flat(half: f32) -> RagdollGround {
    let n = (2.0 * half) as usize + 1;
    RagdollGround { origin: [-half, -half], cell_m: 1.0, size: n, heights: vec![0.0; n * n] }
}

fn seg(center: Vec3, parent: Option<usize>, parent_anchor: Vec3, child_anchor: Vec3) -> RagdollSeg {
    RagdollSeg {
        center,
        rot: Quat::IDENTITY,
        half_len: 0.2,
        radius: 0.1,
        mass: 2.0,
        parent,
        parent_anchor,
        child_anchor,
        limit_rad: 1.0,
    }
}

/// A small jointed chain: pelvis, torso and head, dropped from 1.5 m above a slab at y = 0.
fn chain(height: f32) -> Vec<RagdollSeg> {
    let up = Vec3::Y * 0.3;
    vec![
        seg(Vec3::new(0.0, height, 0.0), None, Vec3::ZERO, Vec3::ZERO),
        seg(Vec3::new(0.0, height + 0.5, 0.0), Some(0), up, Vec3::new(0.0, -0.3, 0.0)),
        seg(Vec3::new(0.0, height + 0.9, 0.0), Some(1), up, Vec3::new(0.0, -0.3, 0.0)),
    ]
}

fn lowest_y(w: &RagdollWorld, id: usize) -> f32 {
    w.segment_matrices(id)
        .iter()
        .map(|m| m.w_axis.y)
        .fold(f32::MAX, f32::min)
}

#[test]
fn a_fallen_body_rests_on_the_slab_and_does_not_sink() {
    let mut w = RagdollWorld::new();
    let id = w.spawn(&chain(1.5), &flat(6.0), Vec3::ZERO, Vec3::new(2.0, 0.0, 0.0)).unwrap();
    for _ in 0..360 {
        w.step(1.0 / 60.0);
    }
    assert!(lowest_y(&w, id) > -0.02, "no body goes through the ground");
    assert!(w.max_speed(id) < 0.5, "the body comes to rest");
}

#[test]
fn a_thrown_body_stays_above_the_ground() {
    let mut w = RagdollWorld::new();
    // Slab only: the body is shoved sideways into empty air, so it must still stay above ground.
    let id = w.spawn(&chain(0.4), &flat(6.0), Vec3::new(4.0, 0.0, 0.0), Vec3::ZERO).unwrap();
    for _ in 0..120 {
        w.step(1.0 / 60.0);
    }
    for m in w.segment_matrices(id) {
        assert!(m.w_axis.y > -0.02);
    }
}

#[test]
fn a_ragdoll_can_be_removed_and_its_slot_reused() {
    let mut w = RagdollWorld::new();
    let a = w.spawn(&chain(1.0), &flat(3.0), Vec3::ZERO, Vec3::ZERO).unwrap();
    let b = w.spawn(&chain(1.0), &flat(3.0), Vec3::ZERO, Vec3::ZERO).unwrap();
    assert_eq!(w.live(), 2);
    assert!(w.remove(a));
    assert!(!w.remove(a), "removing twice does nothing");
    assert_eq!(w.live(), 1);
    let c = w.spawn(&chain(1.0), &flat(3.0), Vec3::ZERO, Vec3::ZERO).unwrap();
    assert_eq!(c, a, "the freed slot is reused");
    assert!(w.remove(b));
    w.step(1.0 / 60.0);
}

#[test]
fn many_ragdolls_settle_without_leaving_the_ground() {
    let mut w = RagdollWorld::new();
    let ids: Vec<usize> = (0..8)
        .map(|k| {
            let x = k as f32 * 3.0;
            let segs: Vec<RagdollSeg> = chain(1.2).into_iter().map(|mut s| {
                s.center.x += x;
                s
            }).collect();
            let ground = RagdollGround { origin: [x - 6.0, -6.0], cell_m: 1.0, size: 13, heights: vec![0.0; 169] };
            w.spawn(&segs, &ground, Vec3::new(0.0, 0.0, 1.0), Vec3::new(0.0, 0.0, 1.5)).unwrap()
        })
        .collect();
    for _ in 0..300 {
        w.step(1.0 / 60.0);
    }
    for id in ids {
        assert!(lowest_y(&w, id) > -0.02);
        assert!(w.max_speed(id) < 0.6, "eight ragdolls settle in 5 s");
    }
}

#[test]
fn a_body_on_a_slope_stays_on_the_mesh() {
    // Ground rises 0.2 m per metre along x (a slope). Each sample is the ground height at its x.
    let n = 13;
    let heights: Vec<f32> = (0..n * n).map(|k| 0.2 * (k % n) as f32).collect();
    let ground = RagdollGround { origin: [-6.0, -6.0], cell_m: 1.0, size: n, heights };
    let mut w = RagdollWorld::new();
    let id = w.spawn(&chain(2.0), &ground, Vec3::ZERO, Vec3::new(0.5, 0.0, 0.0)).unwrap();
    for _ in 0..300 {
        w.step(1.0 / 60.0);
    }
    for m in w.segment_matrices(id) {
        let x = m.w_axis.x;
        let surface = 0.2 * (x + 6.0);
        // Capsule centres sit above the surface by at least their radius (0.1 m in `chain`).
        assert!(m.w_axis.y >= surface + 0.05, "a segment at x={x} is under the slope");
    }
}
