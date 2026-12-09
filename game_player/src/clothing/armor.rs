//! Bite and slash protection from the worn clothing (V10 S2).
//!
//! The summed armor is capped by `data/clothing.json`. The bite protection also
//! lowers the chance that a bite starts bleeding or an infection (S1).

use super::{config::ClothingConfig, slots::ClothingSlot, state::ClothingState};

impl ClothingState {
    /// Summed bite armor, capped (0..1).
    pub fn bite_armor(&self, cfg: &ClothingConfig) -> f32 {
        self.armor(cfg, |def| def.bite_armor)
            .clamp(0.0, cfg.max_bite_armor.clamp(0.0, 1.0))
    }

    /// Summed slash armor, capped (0..1).
    pub fn slash_armor(&self, cfg: &ClothingConfig) -> f32 {
        self.armor(cfg, |def| def.slash_armor)
            .clamp(0.0, cfg.max_slash_armor.clamp(0.0, 1.0))
    }

    /// Multiplier for the bleed and infection chance of a zombie bite:
    /// the bite armor takes it down, but not below `minWoundChanceMul`.
    pub fn wound_chance_mul(&self, cfg: &ClothingConfig) -> f32 {
        let floor = cfg.min_wound_chance_mul.clamp(0.0, 1.0);
        (1.0 - self.bite_armor(cfg)).clamp(floor, 1.0)
    }

    fn armor(&self, cfg: &ClothingConfig, pick: impl Fn(&super::config::ClothingItemDef) -> f32) -> f32 {
        ClothingSlot::ALL
            .into_iter()
            .filter_map(|slot| {
                let def = cfg.item(self.worn(slot)?)?;
                Some(pick(def).max(0.0))
            })
            .sum()
    }
}
