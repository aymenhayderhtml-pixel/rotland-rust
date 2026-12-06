//! Deterministic emitters: a burst (a shot, an impact) and a steady rate (a fire). Randomness
//! comes from a hash of a seed and a counter, so the same seed always gives the same particles.

use glam::Vec3;

use super::config::PresetDef;
use super::pool::{Particle, ParticlePool};

/// SplitMix64 hash of `seed` mapped to [0, 1).
pub fn hash01(seed: u64) -> f32 {
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// Number of particles a steady `rate` (per second) makes in `dt`, carrying the fraction over.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RateEmitter {
    carry: f32,
}

impl RateEmitter {
    /// Returns how many particles to spawn this step.
    pub fn step(&mut self, rate: f32, dt: f32) -> u32 {
        if !rate.is_finite() || !dt.is_finite() || rate <= 0.0 || dt <= 0.0 {
            return 0;
        }
        self.carry += rate * dt;
        let n = self.carry.floor();
        self.carry -= n;
        n as u32
    }
}

/// A unit vector perpendicular to `dir` (any direction works when `dir` is zero).
fn perpendicular(dir: Vec3) -> (Vec3, Vec3) {
    let up = if dir.y.abs() < 0.99 { Vec3::Y } else { Vec3::X };
    let right = dir.cross(up).normalize_or_zero();
    let right = if right == Vec3::ZERO { Vec3::X } else { right };
    let up2 = right.cross(dir).normalize_or_zero();
    (right, up2)
}

/// Spawns one particle per `count` (from the preset) around `dir` at `origin`. Returns how many
/// the pool accepted. `seed` decides every random value.
pub fn spawn_burst(
    pool: &mut ParticlePool,
    preset: &PresetDef,
    origin: Vec3,
    dir: Vec3,
    seed: u64,
) -> u32 {
    let dir = dir.normalize_or_zero();
    let dir = if dir == Vec3::ZERO { Vec3::Y } else { dir };
    let mut accepted = 0;
    for i in 0..preset.count {
        if spawn_one(pool, preset, origin, dir, seed.wrapping_add(i as u64 * 7919)) {
            accepted += 1;
        }
    }
    accepted
}

/// Spawns `n` particles of `preset` from a steady emitter at `origin` (a fire), direction `dir`.
pub fn spawn_steady(
    pool: &mut ParticlePool,
    preset: &PresetDef,
    origin: Vec3,
    dir: Vec3,
    n: u32,
    seed: u64,
) -> u32 {
    let dir = dir.normalize_or_zero();
    let dir = if dir == Vec3::ZERO { Vec3::Y } else { dir };
    let mut accepted = 0;
    for i in 0..n {
        if spawn_one(pool, preset, origin, dir, seed.wrapping_add(i as u64 * 104_729)) {
            accepted += 1;
        }
    }
    accepted
}

fn spawn_one(
    pool: &mut ParticlePool,
    preset: &PresetDef,
    origin: Vec3,
    dir: Vec3,
    seed: u64,
) -> bool {
    let r = |k: u64| hash01(seed.wrapping_add(k));
    let (right, up) = perpendicular(dir);
    let cone = preset.spread_deg.to_radians() * r(1);
    let phi = std::f32::consts::TAU * r(2);
    let d = dir * cone.cos() + (right * phi.cos() + up * phi.sin()) * cone.sin();
    let speed = lerp(preset.speed[0], preset.speed[1], r(3));
    let life = lerp(preset.life_sec[0], preset.life_sec[1], r(4)).max(1e-3);
    let size0 = lerp(preset.size_m[0], preset.size_m[1], r(5));
    pool.spawn(Particle {
        pos: origin,
        vel: d * speed,
        age: 0.0,
        life,
        size0,
        size1: size0 * preset.size_end,
        color0: preset.color_start,
        color1: preset.color_end,
        gravity: preset.gravity,
        drag: preset.drag,
        additive: preset.additive,
    })
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
