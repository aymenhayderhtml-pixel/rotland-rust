//! Tests of the ridden horse's walk against thin solids and slopes (R52-07c). Names contain `ride_play`.

use glam::{Vec2, Vec3};
use physics::PhysicsWorld;

use super::motion::walk;

/// The eight corners of an axis-aligned box.
fn box_points(min: Vec3, max: Vec3) -> Vec<[f32; 3]> {
    let mut pts = Vec::new();
    for &x in &[min.x, max.x] {
        for &y in &[min.y, max.y] {
            for &z in &[min.z, max.z] {
                pts.push([x, y, z]);
            }
        }
    }
    pts
}

#[test]
fn ride_play_fence_0_1_m_thick_stops_the_ridden_horse_at_gallop() {
    // A 0.1 m thick fence across the horse's path at x = 10 (thin enough to skip past in one step)
    let fence = box_points(Vec3::new(9.95, 0.0, -5.0), Vec3::new(10.05, 1.5, 5.0));
    let mut physics = PhysicsWorld::new();
    physics.add_static(&[fence], Vec3::ZERO, 0.0, 1.0);
    let mut pos = Vec3::ZERO;
    let gallop = Vec3::X * 9.0;
    let mut closest = f32::MIN;
    for frame in 0..120 {
        pos = walk(&physics, pos, gallop, 1.0 / 60.0, &|_| false, &|_, _| 0.0);
        assert!(pos.x < 9.95, "frame {frame}: the horse went through the fence (x {:.3})", pos.x);
        closest = closest.max(pos.x);
    }
    assert!(closest > 8.5, "the horse galloped at the fence and stopped against it (furthest x {closest:.3})");
}

#[test]
fn ride_play_horse_climbs_a_26_deg_slope_without_stopping() {
    // A thick slab rising at 26 deg (under the 35 deg limit): the ground is its top surface
    let t = 26f32.to_radians().tan();
    let top = |x: f32| t * x;
    let mut pts = Vec::new();
    for &x in &[0.0f32, 30.0] {
        for &z in &[-10.0f32, 10.0] {
            pts.push([x, top(x), z]);
            pts.push([x, top(x) - 1.0, z]);
        }
    }
    let mut physics = PhysicsWorld::new();
    physics.add_static(&[pts], Vec3::ZERO, 0.0, 1.0);
    let ground = |x: f32, _z: f32| top(x.clamp(0.0, 30.0));
    let mut pos = Vec3::new(2.0, ground(2.0, 0.0), 0.0);
    let trot = Vec3::X * 4.0;
    let mut climbed = 0.0f32;
    for _ in 0..180 {
        pos = walk(&physics, pos, trot, 1.0 / 60.0, &|_| false, &ground);
        climbed = climbed.max(pos.x);
    }
    assert!(climbed > 10.0, "the horse trotted up the slope, not stopped at the foot (reached x {climbed:.2})");
    let feet = Vec2::new(pos.x, pos.z);
    assert!((pos.y - ground(feet.x, feet.y)).abs() < 1e-3, "the feet stand on the slope");
}
