use super::*;
use glam::Vec3;

fn preset() -> PresetDef {
    PresetDef {
        count: 4,
        rate: 0.0,
        life_sec: [0.5, 0.5],
        size_m: [0.1, 0.1],
        size_end: 2.0,
        speed: [1.0, 1.0],
        spread_deg: 30.0,
        gravity: 0.0,
        drag: 0.0,
        additive: true,
        color_start: [1.0, 0.0, 0.0, 1.0],
        color_end: [0.0, 0.0, 1.0, 0.0],
    }
}

#[test]
fn pool_never_passes_its_cap() {
    let mut pool = ParticlePool::new(3);
    let n = spawn_burst(&mut pool, &preset(), Vec3::ZERO, Vec3::Y, 7);
    assert_eq!(n, 3);
    assert_eq!(pool.len(), 3);
    assert!(!pool.spawn(Particle {
        pos: Vec3::ZERO,
        vel: Vec3::ZERO,
        age: 0.0,
        life: 1.0,
        size0: 0.1,
        size1: 0.1,
        color0: [0.0; 4],
        color1: [0.0; 4],
        gravity: 0.0,
        drag: 0.0,
        additive: false,
    }));
}

#[test]
fn dead_particles_are_removed_in_place() {
    let mut pool = ParticlePool::new(10);
    spawn_burst(&mut pool, &preset(), Vec3::ZERO, Vec3::Y, 1);
    pool.update(0.3);
    assert_eq!(pool.len(), 4);
    pool.update(0.3); // total 0.6 s > 0.5 s life
    assert!(pool.is_empty());
}

#[test]
fn colour_and_size_blend_over_life() {
    let mut pool = ParticlePool::new(4);
    spawn_burst(&mut pool, &preset(), Vec3::ZERO, Vec3::Y, 3);
    pool.update(0.25);
    let mut out = Vec::new();
    pool.fill_instances(true, &mut out);
    assert_eq!(out.len(), 4);
    let i = out[0];
    assert!((i.color[0] - 0.5).abs() < 1e-4, "half way red -> blue: {:?}", i.color);
    assert!((i.color[2] - 0.5).abs() < 1e-4);
    assert!((i.size - 0.15).abs() < 1e-4, "size grows from 0.1 to 0.2: {}", i.size);
    // Smoke (alpha) list is empty when every particle is additive.
    pool.fill_instances(false, &mut out);
    assert!(out.is_empty());
}

#[test]
fn spawning_is_deterministic_for_one_seed() {
    let mut a = ParticlePool::new(8);
    let mut b = ParticlePool::new(8);
    spawn_burst(&mut a, &preset(), Vec3::ONE, Vec3::X, 99);
    spawn_burst(&mut b, &preset(), Vec3::ONE, Vec3::X, 99);
    a.update(0.1);
    b.update(0.1);
    let (mut oa, mut ob) = (Vec::new(), Vec::new());
    a.fill_instances(true, &mut oa);
    b.fill_instances(true, &mut ob);
    assert_eq!(oa, ob);
}

#[test]
fn spread_keeps_particles_near_the_direction() {
    let mut pool = ParticlePool::new(64);
    let p = PresetDef { count: 40, ..preset() };
    spawn_burst(&mut pool, &p, Vec3::ZERO, Vec3::Y, 5);
    let mut out = Vec::new();
    pool.update(0.01);
    pool.fill_instances(true, &mut out);
    for i in &out {
        // 30 degree cone: the upward share never drops below cos(30) of the speed.
        assert!(i.pos.y > 0.0, "particle went down: {:?}", i.pos);
    }
}

#[test]
fn gravity_pulls_down_and_negative_gravity_lifts() {
    let mut pool = ParticlePool::new(2);
    let mut fall = preset();
    fall.gravity = 9.0;
    fall.speed = [0.0, 0.0];
    spawn_burst(&mut pool, &fall, Vec3::ZERO, Vec3::Y, 1);
    pool.update(0.1);
    let mut out = Vec::new();
    pool.fill_instances(true, &mut out);
    assert!(out[0].pos.y < 0.0);

    let mut rise_pool = ParticlePool::new(2);
    let mut rise = preset();
    rise.gravity = -2.0;
    rise.speed = [0.0, 0.0];
    spawn_burst(&mut rise_pool, &rise, Vec3::ZERO, Vec3::Y, 1);
    rise_pool.update(0.1);
    rise_pool.fill_instances(true, &mut out);
    assert!(out[0].pos.y > 0.0);
}

#[test]
fn rate_emitter_carries_fractions() {
    let mut e = RateEmitter::default();
    let total: u32 = (0..60).map(|_| e.step(10.0, 1.0 / 60.0)).sum();
    assert_eq!(total, 10);
    assert_eq!(e.step(0.0, 1.0), 0);
    assert_eq!(e.step(10.0, -1.0), 0);
}

#[test]
fn hash_is_in_unit_range_and_varies() {
    let vals: Vec<f32> = (0..100).map(hash01).collect();
    assert!(vals.iter().all(|v| (0.0..1.0).contains(v)));
    assert!(vals.windows(2).any(|w| w[0] != w[1]));
}

#[test]
fn repo_config_loads_every_preset_and_budget() {
    let c = ParticleConfig::load().expect("data/particles.json loads");
    for name in ["muzzleSpark", "muzzleSmoke", "impactSpark", "impactDustGround", "impactDustWall", "campfireFlame", "campfireSmoke"] {
        let p = c.preset(name).unwrap_or_else(|| panic!("missing preset {name}"));
        assert!(p.life_sec[0] > 0.0 && p.life_sec[1] >= p.life_sec[0], "{name} life");
    }
    assert!(c.budget_for("low") < c.budget_for("medium"));
    assert!(c.budget_for("medium") <= c.budget_for("high"));
}
