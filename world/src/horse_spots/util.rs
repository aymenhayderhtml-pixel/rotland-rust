//! Deterministic hashing and small geometry helpers for herd placement.

use glam::Vec2;

pub(super) fn point_seg_dist_sq(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq <= 1e-6 {
        return p.distance_squared(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    p.distance_squared(a + ab * t)
}

pub(super) fn mix_cell(seed: u64, cx: i32, cz: i32) -> u64 {
    let mut h = seed ^ 0x517c_c1b7_2722_0a95;
    h = splitmix64(h ^ (cx as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    splitmix64(h ^ (cz as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
}

pub(super) fn splitmix64(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); // new: DECISIONS 2026-12-01 (splitmix64)
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); // new: DECISIONS 2026-12-01 (splitmix64)
    x ^ (x >> 31) // new: DECISIONS 2026-12-01 (splitmix64)
}

pub(super) fn next_u32(state: &mut u64) -> u32 {
    *state = splitmix64(*state);
    (*state >> 32) as u32 // new: DECISIONS 2026-12-01 (upper 32 bits)
}

pub(super) fn rand_f32(state: &mut u64) -> f32 {
    // new: DECISIONS 2026-12-01 (24-bit mantissa uniform [0, 1))
    (next_u32(state) >> 8) as f32 / (1u32 << 24) as f32
}
