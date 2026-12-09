//! How much warmth the worn clothing keeps (V10 S2). Wet layers keep less.

use super::{config::ClothingConfig, slots::ClothingSlot, state::ClothingState};

impl ClothingState {
    /// Total warmth points of the worn layers, wetness taken off.
    pub fn warmth_points(&self, cfg: &ClothingConfig) -> f32 {
        let loss = cfg.wetness.wet_warmth_loss.clamp(0.0, 1.0);
        ClothingSlot::ALL
            .into_iter()
            .filter_map(|slot| {
                let item_id = self.worn(slot)?;
                let def = cfg.item(item_id)?;
                let wet = self.wetness(slot).clamp(0.0, 1.0);
                Some(def.warmth.max(0.0) * (1.0 - loss * wet))
            })
            .sum()
    }

    /// Warmth as 0..1 insulation for the body temperature model (`maxWarmth` = 1.0).
    pub fn warmth_insulation(&self, cfg: &ClothingConfig) -> f32 {
        if cfg.max_warmth <= 0.0 {
            return 0.0;
        }
        (self.warmth_points(cfg) / cfg.max_warmth).clamp(0.0, 1.0)
    }
}
