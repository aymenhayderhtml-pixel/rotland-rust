use super::*;
use glam::Vec3;

fn cfg(max: usize) -> ImpactMarksConfig {
    ImpactMarksConfig {
        version: 1,
        max_bullet_holes: max,
        hole_lifetime_sec: 10.0,
        hole_fade_sec: 2.0,
        hole_radius_m: 0.05,
        hole_lift_m: 0.02,
    }
}

#[test]
fn ring_overwrites_the_oldest_and_never_grows() {
    let mut r = Ring::new(3);
    for i in 0..10 {
        r.push(i);
    }
    assert_eq!(r.len(), 3);
    assert_eq!(r.capacity(), 3);
    let mut held: Vec<i32> = r.iter().copied().collect();
    held.sort();
    assert_eq!(held, vec![7, 8, 9]);
}

#[test]
fn ring_zero_capacity_is_one() {
    let mut r = Ring::new(0);
    r.push(1);
    r.push(2);
    assert_eq!(r.capacity(), 1);
    assert_eq!(r.iter().copied().collect::<Vec<_>>(), vec![2]);
    r.clear();
    assert!(r.is_empty());
}

#[test]
fn hole_pool_is_capped_by_config() {
    let mut h = BulletHoles::new(&cfg(4));
    for i in 0..50 {
        h.push(Vec3::new(i as f32, 1.0, 0.0), Vec3::Z);
    }
    assert_eq!(h.len(), 4);
}

#[test]
fn holes_fade_then_disappear() {
    let mut h = BulletHoles::new(&cfg(8));
    h.push(Vec3::ZERO, Vec3::Y);
    assert_eq!(h.visible().count(), 1);
    assert_eq!(h.visible().next().map(|(_, s)| s), Some(1.0));
    h.tick(8.5); // inside the 2 s fade (fade starts at 8 s)
    let s = h.visible().next().map(|(_, s)| s).unwrap_or(0.0);
    assert!(s > 0.0 && s < 1.0, "scale {s}");
    h.tick(2.0); // past the 10 s lifetime
    assert_eq!(h.visible().count(), 0);
    assert_eq!(h.len(), 1, "a faded hole stays in the ring until it is replaced");
}

#[test]
fn scale_is_one_fresh_and_zero_after_lifetime() {
    let h = BulletHoles::new(&cfg(8));
    assert_eq!(h.scale_at(0.0), 1.0);
    assert_eq!(h.scale_at(7.9), 1.0);
    assert!(h.scale_at(9.0) < 1.0);
    assert_eq!(h.scale_at(10.0), 0.0);
}

#[test]
fn zero_normal_becomes_up_and_bad_position_is_dropped() {
    let mut h = BulletHoles::new(&cfg(8));
    h.push(Vec3::ONE, Vec3::ZERO);
    h.push(Vec3::new(f32::NAN, 0.0, 0.0), Vec3::Y);
    assert_eq!(h.len(), 1);
    let (hole, _) = h.visible().next().expect("one hole");
    assert_eq!(hole.normal, Vec3::Y);
}

#[test]
fn bad_dt_does_not_age_holes() {
    let mut h = BulletHoles::new(&cfg(8));
    h.push(Vec3::ZERO, Vec3::Y);
    h.tick(-3.0);
    h.tick(f32::NAN);
    assert_eq!(h.visible().next().map(|(hole, _)| hole.age), Some(0.0));
}

#[test]
fn repo_config_loads() {
    let c = ImpactMarksConfig::load().expect("data/impact_marks.json loads");
    assert!(c.max_bullet_holes >= 1);
    assert!(c.hole_fade_sec < c.hole_lifetime_sec);
}
