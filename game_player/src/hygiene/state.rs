//! The gas mask, its filter and the toxic air of the badlands, saved under `hygiene`.

use serde::{Deserialize, Serialize};

use super::config::HygieneConfig;

/// Save id of the hygiene state in the save file's extra systems.
pub const HYGIENE_SAVE_ID: &str = "hygiene";

/// One frame of hygiene upkeep.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HygieneTick {
    /// Health to remove this frame (badlands toxic air, less with a working mask).
    pub toxic_damage: f32,
    /// Filter left after the drain (0..1).
    pub filter_left: f32,
}

/// The worn mask and the filter left in it (save key `hygiene`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct HygieneState {
    mask_worn: bool,
    /// Filter life, 1.0 is a fresh filter.
    filter: f32,
    /// Last toxic damage per second (0 when safe); shown on the HUD, not saved.
    #[serde(skip)]
    toxic_rate: f32,
}

impl Default for HygieneState {
    fn default() -> Self {
        Self {
            mask_worn: false,
            filter: 1.0,
            toxic_rate: 0.0,
        }
    }
}

impl HygieneState {
    /// Mask off and a fresh filter.
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mask_worn(&self) -> bool {
        self.mask_worn
    }

    /// Filter life left (0..1).
    pub fn filter_frac(&self) -> f32 {
        self.filter.clamp(0.0, 1.0)
    }

    /// True when the mask is on and still has filter left.
    pub fn mask_works(&self) -> bool {
        self.mask_worn && self.filter > 0.0
    }

    /// Toxic damage per second of the last tick (HUD).
    pub fn toxic_rate(&self) -> f32 {
        self.toxic_rate
    }

    /// Puts the mask on or takes it off; returns true when it is now worn.
    pub fn toggle_mask(&mut self) -> bool {
        self.mask_worn = !self.mask_worn;
        self.mask_worn
    }

    /// Fills the filter from a fresh one; false when it is already full.
    pub fn refill_filter(&mut self) -> bool {
        if self.filter >= 1.0 {
            return false;
        }
        self.filter = 1.0;
        true
    }

    /// Drains the filter while the mask is worn and works out the badlands toxic damage.
    pub fn tick(&mut self, dt: f32, in_badlands: bool, cfg: &HygieneConfig) -> HygieneTick {
        let mut out = HygieneTick::default();
        if dt <= 0.0 || !dt.is_finite() {
            out.filter_left = self.filter;
            return out;
        }
        if self.mask_worn {
            self.filter = (self.filter - cfg.filter_drain_per_sec * dt).max(0.0);
        }
        let protection = if self.mask_works() {
            cfg.mask_protection.clamp(0.0, 1.0)
        } else {
            0.0
        };
        let rate = if in_badlands {
            cfg.badlands_damage_per_sec.max(0.0) * (1.0 - protection)
        } else {
            0.0
        };
        self.toxic_rate = rate;
        out.toxic_damage = rate * dt;
        out.filter_left = self.filter;
        out
    }

    /// Save value for the `hygiene` key.
    pub fn to_save(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }

    /// Restores from a save value; broken data keeps the current state.
    pub fn from_save(&mut self, data: &serde_json::Value) {
        if let Ok(state) = serde_json::from_value::<HygieneState>(data.clone()) {
            *self = state;
        }
    }
}
