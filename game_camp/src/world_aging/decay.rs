//! World aging rules (V10 W7): lamps that die for good, and food loot that goes stale.
//! Every rule is a pure function of the config, the game day and the position.

use super::config::WorldAgingConfig;

/// Whole game days past `first_day` (zero on and before the first day).
pub fn days_passed(cfg: &WorldAgingConfig, day: i32) -> f32 {
    (day - cfg.first_day).max(0) as f32
}

/// Seeded hash in `[0, 1)` of a world position (x and z) and a salt.
pub fn pos_hash(x: f32, z: f32, seed: u32, salt: u32) -> f32 {
    let mut h = seed ^ salt.wrapping_mul(0x9E37_79B9);
    h = mix(h ^ x.to_bits());
    h = mix(h ^ z.to_bits().rotate_left(13));
    (h >> 8) as f32 / (1u32 << 24) as f32
}

fn mix(mut h: u32) -> u32 {
    h ^= h >> 16;
    h = h.wrapping_mul(0x7FEB_352D);
    h ^= h >> 15;
    h = h.wrapping_mul(0x846C_A68B);
    h ^ (h >> 16)
}

/// Share of street and house lamps that are dead for good on `day`.
pub fn lamp_dead_share(cfg: &WorldAgingConfig, day: i32) -> f32 {
    (cfg.lamp_dead_per_day * days_passed(cfg, day)).clamp(0.0, cfg.lamp_dead_max_share)
}

/// True when the lamp at `(x, z)` is dead on `day`. Once dead it stays dead, because
/// the share only grows and each lamp keeps its own fixed hash.
pub fn lamp_is_dead(cfg: &WorldAgingConfig, x: f32, z: f32, day: i32) -> bool {
    let share = lamp_dead_share(cfg, day);
    share > 0.0 && pos_hash(x, z, cfg.seed, 1) < share
}

/// Fresh-food loot chance on `day`: the base chance, less what the days have taken,
/// never below `loot_fresh_floor` of the base. Result stays in `0..=1`.
pub fn fresh_food_chance(cfg: &WorldAgingConfig, base: f32, day: i32) -> f32 {
    let mult = (1.0 - cfg.loot_fresh_per_day * days_passed(cfg, day)).max(cfg.loot_fresh_floor);
    (base * mult).clamp(0.0, 1.0)
}
