//! Tests for the minimap noise ring pool (R61-04). Pure: no drawing.

use game::map::{NoiseKind, NoiseRingConfig, NoiseRings};
use glam::Vec2;

const REAL_JSON: &str = include_str!("../../../data/noise_rings.json");

fn pool(cap: usize, lifetime: f32) -> NoiseRings {
    NoiseRings::new(NoiseRingConfig {
        cap,
        lifetime_seconds: lifetime,
    })
}

#[test]
fn noise_ring_json_reads_cap_and_lifetime() {
    let cfg = NoiseRingConfig::from_json(REAL_JSON).expect("data/noise_rings.json must load");
    assert_eq!(cfg.cap, 24);
    assert!((cfg.lifetime_seconds - 6.0).abs() < 1e-6);
}

#[test]
fn noise_ring_json_rejects_zero_cap() {
    let zero = r#"{"cap": 0, "lifetimeSeconds": 6.0}"#;
    assert!(NoiseRingConfig::from_json(zero).is_err());
    let too_big = r#"{"cap": 201, "lifetimeSeconds": 6.0}"#;
    assert!(NoiseRingConfig::from_json(too_big).is_err());
    let no_life = r#"{"cap": 24, "lifetimeSeconds": 0.0}"#;
    assert!(NoiseRingConfig::from_json(no_life).is_err());
}

#[test]
fn noise_ring_push_ignores_zero_radius() {
    let mut rings = pool(24, 6.0);
    rings.push(NoiseKind::Gun, Vec2::ZERO, 0.0);
    rings.push(NoiseKind::Gun, Vec2::ZERO, -5.0);
    assert!(rings.rings().is_empty());
    rings.push(NoiseKind::Gun, Vec2::ZERO, 1.0);
    assert_eq!(rings.rings().len(), 1);
}

#[test]
fn noise_ring_pool_never_passes_the_cap() {
    let mut rings = pool(24, 6.0);
    for i in 0..100 {
        rings.push(NoiseKind::Scream, Vec2::new(i as f32, 0.0), 10.0);
    }
    assert_eq!(rings.rings().len(), 24);
}

#[test]
fn noise_ring_full_pool_replaces_the_oldest() {
    let mut rings = pool(24, 6.0);
    for _ in 0..24 {
        rings.push(NoiseKind::Gun, Vec2::ZERO, 10.0);
    }
    // tick() counts at most 1 s per call, so two calls make 2 s.
    rings.tick(1.0);
    rings.tick(1.0);
    rings.push(NoiseKind::Car, Vec2::new(7.0, 7.0), 40.0);
    // One old ring (age 2.0) is replaced; the new ring is age 0 and the pool is still full.
    assert_eq!(rings.rings().len(), 24);
    let old_left = rings.rings().iter().filter(|r| (r.age - 2.0).abs() < 1e-6).count();
    assert_eq!(old_left, 23);
    let newest = rings
        .rings()
        .iter()
        .find(|r| r.kind == NoiseKind::Car)
        .expect("new ring must be in the pool");
    assert!(newest.age.abs() < 1e-6);
}

#[test]
fn noise_ring_full_pool_drops_the_oldest_not_the_newest() {
    let mut rings = pool(2, 6.0);
    rings.push(NoiseKind::Gun, Vec2::new(1.0, 0.0), 10.0);
    rings.tick(1.0);
    rings.tick(1.0);
    rings.tick(1.0);
    rings.push(NoiseKind::Car, Vec2::new(2.0, 0.0), 10.0);
    rings.push(NoiseKind::Scream, Vec2::new(3.0, 0.0), 10.0);
    let kinds: Vec<NoiseKind> = rings.rings().iter().map(|r| r.kind).collect();
    assert!(!kinds.contains(&NoiseKind::Gun), "the oldest ring must go");
    assert!(kinds.contains(&NoiseKind::Car));
    assert!(kinds.contains(&NoiseKind::Scream));
}

#[test]
fn noise_ring_tick_expires_after_lifetime() {
    let mut rings = pool(24, 6.0);
    rings.push(NoiseKind::Gun, Vec2::ZERO, 10.0);
    rings.tick(0.5);
    for _ in 0..10 {
        rings.tick(0.5);
    }
    rings.tick(0.4); // 5.9 s total
    assert_eq!(rings.rings().len(), 1, "still alive at 5.9 s");
    rings.tick(0.2); // 6.1 s total
    assert!(rings.rings().is_empty(), "gone after 6.0 s");
}

#[test]
fn noise_ring_tick_clamps_a_huge_step() {
    let mut rings = pool(24, 6.0);
    rings.push(NoiseKind::Gun, Vec2::ZERO, 10.0);
    rings.tick(100.0);
    assert!((rings.rings()[0].age - 1.0).abs() < 1e-6);
}

#[test]
fn noise_ring_fade_goes_from_one_to_zero() {
    let mut rings = pool(24, 6.0);
    rings.push(NoiseKind::Gun, Vec2::ZERO, 10.0);
    let fresh = rings.rings()[0];
    assert!((rings.fade(&fresh) - 1.0).abs() < 1e-6);
    rings.tick(1.0);
    rings.tick(1.0);
    rings.tick(1.0);
    let half = rings.rings()[0];
    assert!((rings.fade(&half) - 0.5).abs() < 1e-6);
}

#[test]
fn noise_ring_keeps_kind_and_position() {
    let mut rings = pool(24, 6.0);
    rings.push(NoiseKind::Car, Vec2::new(3.0, 4.0), 40.0);
    let ring = rings.rings()[0];
    assert_eq!(ring.kind, NoiseKind::Car);
    assert_eq!(ring.position, Vec2::new(3.0, 4.0));
    assert!((ring.radius - 40.0).abs() < 1e-6);
}

#[test]
fn noise_ring_clear_empties_the_pool() {
    let mut rings = pool(24, 6.0);
    rings.push(NoiseKind::Gun, Vec2::ZERO, 10.0);
    rings.push(NoiseKind::Scream, Vec2::ZERO, 10.0);
    rings.clear();
    assert!(rings.rings().is_empty());
}
