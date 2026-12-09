//! What a dead raider drops.

use super::config::RaiderConfig;
use super::rng::RaiderRng;

/// Rolls the loot table: each entry drops its own chance, with a count in min..=max.
pub fn roll_loot(cfg: &RaiderConfig, rng: &mut RaiderRng) -> Vec<(String, u32)> {
    let mut out = Vec::new();
    for entry in &cfg.loot {
        if !rng.chance(entry.chance) {
            continue;
        }
        let span = entry.max.saturating_sub(entry.min);
        let count = entry.min
            + if span == 0 {
                0
            } else {
                (rng.next_u64() % u64::from(span + 1)) as u32
            };
        if count > 0 {
            out.push((entry.item.clone(), count));
        }
    }
    out
}
