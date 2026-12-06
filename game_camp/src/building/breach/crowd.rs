//! Group pushing (R84): zombies that press on the same door, window or barricade add their damage
//! together, with a bonus for the number pushing and a cap on both the count and the bonus.

use std::collections::HashMap;

use super::config::BreachConfig;

/// Damage multiplier for `pushers` zombies on one part. One pusher gives `1.0`; each extra pusher
/// adds `pushBonusPerExtra`, up to `maxPushers` pushers and `pushBonusCap` in total.
pub fn push_multiplier(pushers: u32, cfg: &BreachConfig) -> f32 {
    let n = pushers.clamp(1, cfg.max_pushers.max(1)) as f32;
    let bonus = cfg.push_bonus_per_extra.max(0.0) * (n - 1.0);
    (1.0 + bonus).min(cfg.push_bonus_cap.max(1.0))
}

/// Damage of one hit on a part: `base` (the zombie's hit) times the part's kind multiplier times
/// the crowd multiplier. Parts that do not break (walls) pass `kind_mult` of `1.0`.
pub fn hit_amount(base: f32, kind_mult: f32, pushers: u32, cfg: &BreachConfig) -> f32 {
    base * kind_mult * push_multiplier(pushers, cfg)
}

/// Counts how many attackers push on each part. `targets` holds the part each attacker is hitting.
pub fn count_pushers(targets: &[Option<u32>], out: &mut HashMap<u32, u32>) {
    out.clear();
    for part in targets.iter().flatten() {
        *out.entry(*part).or_insert(0) += 1;
    }
}

/// Seconds for a crowd of `pushers` to break a part with `hp` health, when each zombie hits for
/// `hit_damage` every `interval` seconds. `None` when nothing pushes or the interval is not positive.
pub fn seconds_to_break(hp: f32, hit_damage: f32, interval: f32, pushers: u32, cfg: &BreachConfig) -> Option<f32> {
    if pushers == 0 || interval <= 0.0 || hit_damage <= 0.0 {
        return None;
    }
    let per_second = hit_amount(hit_damage, 1.0, pushers, cfg) * pushers.min(cfg.max_pushers.max(1)) as f32 / interval;
    (per_second > 0.0).then(|| hp.max(0.0) / per_second)
}
