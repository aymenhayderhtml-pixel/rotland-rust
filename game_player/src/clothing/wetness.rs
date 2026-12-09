//! Getting the worn clothing wet and dry again (V10 S2).
//!
//! Rain and swimming soak the layers (waterproofing keeps some out, outer layers soak
//! first). A lit fire dries them much faster than the air.

use super::{config::ClothingConfig, slots::ClothingSlot, state::ClothingState};

impl ClothingState {
    /// Advances wetness by `dt` seconds. `rain` is 0 (dry) .. 1 (pouring);
    /// `swimming` soaks everything; `near_fire` dries it fast.
    pub fn step_wetness(
        &mut self,
        cfg: &ClothingConfig,
        dt: f32,
        rain: f32,
        swimming: bool,
        near_fire: bool,
    ) {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        if dt <= 0.0 {
            return;
        }
        let wet = &cfg.wetness;
        let soak_per_sec = if swimming {
            wet.swim_soak_per_sec
        } else {
            wet.rain_soak_per_sec * rain.clamp(0.0, 1.5)
        };
        let dry_per_sec = if near_fire {
            wet.dry_near_fire_per_sec
        } else {
            wet.dry_per_sec
        };
        for slot in ClothingSlot::ALL {
            let i = slot.index();
            let waterproof = self.worn(slot)
                .and_then(|id| cfg.item(id))
                .map_or(0.0, |def| def.waterproof.clamp(0.0, 1.0));
            let inner_mul = match slot {
                ClothingSlot::Torso | ClothingSlot::Legs => {
                    wet.inner_layer_soak_mul.clamp(0.0, 1.0)
                }
                _ => 1.0,
            };
            let soaked = soak_per_sec * (1.0 - waterproof) * inner_mul;
            // A soaking layer does not dry at the same time, unless a fire dries it.
            let dried = if near_fire || soaked <= 0.0 { dry_per_sec } else { 0.0 };
            self.wet[i] = (self.wet[i] + (soaked - dried) * dt).clamp(0.0, 1.0);
        }
    }

    /// The wettest layer (0..1), for a HUD or a test.
    pub fn wettest(&self) -> f32 {
        self.wet.iter().copied().fold(0.0, f32::max)
    }
}
