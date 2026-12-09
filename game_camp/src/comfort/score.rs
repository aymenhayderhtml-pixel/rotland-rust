//! The comfort score: what near the player adds how much, capped at the maximum.

use super::config::ComfortConfig;

/// What the comfort rule reads this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct ComfortInput<'a> {
    /// Model or prop ids within `radiusM` of the player.
    pub nearby_models: &'a [&'a str],
    /// The player is under a roof (inside a building).
    pub indoors: bool,
    /// A lit campfire is within `radiusM`.
    pub fire_lit: bool,
}

/// Adds up every category's points, counting each category at most `maxCount` times,
/// then clamps the total to `maxScore` (0..=15 with the shipped data).
pub fn score(input: &ComfortInput<'_>, cfg: &ComfortConfig) -> u32 {
    let mut total = 0u32;
    for cat in &cfg.categories {
        let mut count = input
            .nearby_models
            .iter()
            .filter(|model| cat.matches(model))
            .count() as u32;
        if cat.indoors && input.indoors {
            count += 1;
        }
        if cat.fire_lit && input.fire_lit {
            count += 1;
        }
        total = total.saturating_add(cat.points.saturating_mul(count.min(cat.max_count)));
    }
    total.min(cfg.max_score)
}
