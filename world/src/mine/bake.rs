//! Baked lamp light for the cave rock (MINE-3B). The mine lamps never move, so each cave vertex gets
//! the light of the lamps near it at build time: energy times the lamp's falloff (the same curve as the
//! shader's small lights), Lambert on the air-facing normal, and a soft shadow marched through the
//! carved shape (no rock noise). The intensity goes into the vertex colour's ALPHA byte, square-root
//! encoded: `a = round(255 * sqrt(I / bakedMax))`. The shader squares it again (engine lit.wgsl).

use glam::Vec3;

use super::config::MineConfig;
use super::lamps::{local_lamps, LampConfig};
use super::sdf::CarvedShape;

/// Alpha byte of an intensity (sqrt encoded, clamped to 0..bakedMax).
pub fn encode(intensity: f32, baked_max: f32) -> u8 {
    (f32::from(u8::MAX) * (intensity / baked_max).clamp(0.0, 1.0).sqrt()).round() as u8
}

/// Intensity of an alpha byte: `bakedMax * (a / 255)^2`, the inverse of `encode`.
pub fn decode(alpha: u8, baked_max: f32) -> f32 {
    let a = f32::from(alpha) / f32::from(u8::MAX);
    baked_max * a * a
}

/// Soft shadow from `from` toward the lamp at `to`: 0 when the march meets rock, 1 when clear.
/// Each step moves by the clearance to the rock (kept between `stepMinM` and `stepMaxM`); the
/// penumbra term is `softK * clearance / t` (Inigo Quilez's soft shadow).
pub fn shadow(cfg: &LampConfig, shape: &CarvedShape, from: Vec3, to: Vec3) -> f32 {
    let span = to - from;
    let dist = span.length();
    if dist < 1e-3 {
        return 1.0;
    }
    let dir = span / dist;
    let mut res = 1.0f32;
    let mut t = cfg.bias_m;
    for _ in 0..cfg.shadow_steps {
        if t >= dist - cfg.step_min_m {
            break;
        }
        let h = shape.carved_distance(from + dir * t);
        if h >= 0.0 {
            return 0.0;
        }
        let clearance = -h;
        res = res.min(cfg.soft_k * clearance / t);
        t += clearance.clamp(cfg.step_min_m, cfg.step_max_m);
    }
    res.clamp(0.0, 1.0)
}

/// Light intensity at the cave point `p` (mine-local) with air-facing normal `n`, from `lamps`.
/// Each lamp in range adds `energy * falloff * max(0, n.l) * shadow`.
pub fn intensity(cfg: &LampConfig, shape: &CarvedShape, lamps: &[Vec3], p: Vec3, n: Vec3) -> f32 {
    let mut sum = 0.0;
    for &lp in lamps {
        let to = lp - p;
        let d = to.length();
        if d >= cfg.range_m || d < 1e-3 {
            continue;
        }
        let ndl = n.dot(to / d).max(0.0);
        if ndl <= 0.0 {
            continue;
        }
        // The shader's small-light falloff: (1 - (d / range)^4)^2 / max(d, 1).
        let mut nd = d / cfg.range_m;
        nd = nd * nd;
        nd = nd * nd;
        let nd = (1.0 - nd).max(0.0);
        let att = nd * nd / d.max(1.0);
        // Start the march just off the rock, along the normal.
        let lit = shadow(cfg, shape, p + n * cfg.bias_m, lp);
        sum += cfg.energy * att * ndl * lit;
    }
    sum
}

/// Writes the baked light into the alpha of every vertex colour of one block (RGB is left alone).
/// `bounds` is the block's mine-local box; the carved shape is taken over the block grown by the
/// lamp range, so a shadow can come from a part outside the block.
pub fn apply(cfg: &MineConfig, seed: i32, bounds: (Vec3, Vec3), positions: &[Vec3], normals: &[Vec3], colors: &mut [[u8; 4]]) {
    let lamps = local_lamps(cfg);
    let shape = CarvedShape::near(cfg, seed, bounds.0, bounds.1, cfg.lamps.range_m);
    for ((c, &p), &grad) in colors.iter_mut().zip(positions).zip(normals) {
        // The surface normal points into the rock; the light comes from the air side.
        let air_n = -grad.normalize_or_zero();
        let i = intensity(&cfg.lamps, &shape, &lamps, p, air_n);
        c[3] = encode(i, cfg.lamps.baked_max);
    }
}
