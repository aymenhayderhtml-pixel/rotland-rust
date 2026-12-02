//! Wild horses against solid props (R52-05): a car-sized box, a thin fence at gallop, a tree,
//! an empty plain (no false stops) and a horse that starts inside a box.

use std::collections::HashSet;

use game::horse_herds::{HerdStepConfig, HorseHerds};
use glam::Vec3;
use physics::{CharacterMover, PhysicsWorld};

use super::{flat_ground, make_spot, no_block};

/// Same capsule as `horse_tame_play/follow.rs` `horse_mover` (radius 0.6 m, height 1.6 m).
fn body() -> CharacterMover {
    CharacterMover::new(0.6, 1.6)
}

/// Corners of an axis-aligned box centred on the origin.
fn box_points(half: Vec3) -> Vec<[f32; 3]> {
    let mut pts = Vec::with_capacity(8);
    for x in [-half.x, half.x] {
        for y in [-half.y, half.y] {
            for z in [-half.z, half.z] {
                pts.push([x, y, z]);
            }
        }
    }
    pts
}

fn world_with_box(center: Vec3, half: Vec3) -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    world.add_static(&[box_points(half)], center, 0.0, 1.0);
    world
}

/// Planar distance from `p` to the box footprint (0 inside it).
fn flat_dist_to_box(p: Vec3, center: Vec3, half: Vec3) -> f32 {
    let dx = ((p.x - center.x).abs() - half.x).max(0.0);
    let dz = ((p.z - center.z).abs() - half.z).max(0.0);
    (dx * dx + dz * dz).sqrt()
}

fn herd_with(count: usize, herd_uid: u64, center: Vec3) -> HorseHerds {
    let cfg = HerdStepConfig::from_repo().expect("load horse_herds.json");
    let mut herds = HorseHerds::new(cfg);
    herds.sync_spots(&[make_spot(herd_uid, center, count)], &HashSet::new(), Vec3::ZERO);
    herds
}

const PLAYER: Vec3 = Vec3::new(0.0, 0.0, -30.0);

#[test]
fn solid_horse_box_on_path_is_walked_round_not_entered() {
    // A car-sized box (0.4 m thick, 4 m long, 2 m high) lies on the path, 6 m ahead of the herd.
    let mut herds = herd_with(3, 501, Vec3::ZERO);
    let center = Vec3::new(0.0, 1.0, 6.0);
    let half = Vec3::new(0.2, 1.0, 2.0);
    let world = world_with_box(center, half);
    let body = body();
    herds.spook_herd(501, Vec3::new(0.0, 0.0, -20.0));
    let mut worst = f32::MAX;
    for _ in 0..100 {
        herds.step_herds(0.1, PLAYER, false, false, 0.0, &[], &flat_ground, &no_block, &world, &body);
        for h in herds.horses() {
            worst = worst.min(flat_dist_to_box(h.position, center, half));
        }
    }
    println!("solid_horse box: closest approach {worst:.3} m over 10 s");
    assert!(worst >= 0.5, "a horse came {worst:.3} m from the box (needs >= 0.5 m)");
}

#[test]
fn solid_horse_thin_fence_holds_at_gallop() {
    // A 0.1 m thick, 2 m high, 20 m long fence across the path at x = 8, horses fleeing along +x.
    let mut herds = herd_with(3, 502, Vec3::ZERO);
    let center = Vec3::new(8.0, 1.0, 0.0);
    let world = world_with_box(center, Vec3::new(0.05, 1.0, 10.0));
    let body = body();
    herds.spook_herd(502, Vec3::new(-20.0, 0.0, 0.0));
    let mut furthest = f32::MIN;
    for _ in 0..60 {
        herds.step_herds(0.05, PLAYER, false, false, 0.0, &[], &flat_ground, &no_block, &world, &body);
        for h in herds.horses() {
            furthest = furthest.max(h.position.x);
        }
    }
    println!("solid_horse fence: furthest x {furthest:.3} m in 3 s (fence face at 7.95 m)");
    assert!(furthest < 8.2, "a horse got to x {furthest:.3} m, past the fence");
    assert!(furthest > 4.0, "horses did not run at the fence (furthest x {furthest:.3} m)");
}

#[test]
fn solid_horse_tree_stops_at_0_6_m() {
    // A 0.5 x 3 x 0.5 m tree directly ahead of a lone horse fleeing along +x.
    let mut herds = herd_with(1, 503, Vec3::ZERO);
    let center = Vec3::new(8.0, 1.5, 0.0);
    let half = Vec3::new(0.25, 1.5, 0.25);
    let world = world_with_box(center, half);
    let body = body();
    herds.spook_herd(503, Vec3::new(-20.0, 0.0, 0.0));
    for _ in 0..60 {
        herds.step_herds(0.05, PLAYER, false, false, 0.0, &[], &flat_ground, &no_block, &world, &body);
    }
    let end = herds.horses().next().expect("one horse").position;
    let gap = flat_dist_to_box(end, center, half);
    println!("solid_horse tree: final gap {gap:.3} m, horse at x {:.3} m", end.x);
    assert!(gap >= 0.6, "the horse ended {gap:.3} m from the tree (needs >= 0.6 m)");
    assert!(end.x > 4.0, "the horse did not run at the tree (x {:.3} m)", end.x);
}

#[test]
fn solid_horse_empty_plain_keeps_gallop_speed() {
    // No colliders: the solid walk must not slow a fleeing horse down.
    let mut herds = herd_with(1, 504, Vec3::ZERO);
    let world = PhysicsWorld::new();
    let body = body();
    let dt = 0.05f32;
    herds.spook_herd(504, Vec3::new(-20.0, 0.0, 0.0));
    let gallop = herds.config.gallop_speed_mps;
    let mut at_two = None;
    let mut prev = herds.horses().next().expect("one horse").position;
    for frame in 1..=80 {
        herds.step_herds(dt, PLAYER, false, false, 0.0, &[], &flat_ground, &no_block, &world, &body);
        let p = herds.horses().next().expect("one horse").position;
        let step = Vec3::new(p.x - prev.x, 0.0, p.z - prev.z).length();
        if frame > 40 {
            assert!(step <= gallop * dt * 1.02, "frame {frame}: step {step:.4} m is above gallop");
        }
        if frame == 40 {
            at_two = Some(p);
        }
        prev = p;
    }
    let mid = at_two.expect("position at 2 s");
    let run = Vec3::new(prev.x - mid.x, 0.0, prev.z - mid.z).length();
    let speed = run / 2.0;
    println!("solid_horse plain: speed over seconds 2-4 {speed:.3} m/s (gallop {gallop} m/s)");
    assert!(speed >= gallop * 0.98 && speed <= gallop * 1.02, "speed {speed:.3} m/s is not within 2% of {gallop}");
}

#[test]
fn solid_horse_starting_inside_a_box_gets_out() {
    // The herd spot sits inside a 1 m box: the horse must leave it, not stay stuck in it.
    let mut herds = herd_with(1, 505, Vec3::new(0.0, 0.0, 6.0));
    let center = Vec3::new(0.0, 1.0, 6.0);
    let half = Vec3::new(0.5, 1.0, 0.5);
    let world = world_with_box(center, half);
    let body = body();
    herds.spook_herd(505, Vec3::new(0.0, 0.0, 0.0));
    for _ in 0..40 {
        herds.step_herds(0.05, PLAYER, false, false, 0.0, &[], &flat_ground, &no_block, &world, &body);
    }
    let end = herds.horses().next().expect("one horse").position;
    let gap = flat_dist_to_box(end, center, half);
    println!("solid_horse inside: final gap {gap:.3} m, horse at z {:.3} m", end.z);
    assert!(gap >= 0.5, "the horse is still {gap:.3} m from the box edge, stuck inside it");
}
