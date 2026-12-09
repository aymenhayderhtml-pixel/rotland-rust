//! The Rested buff: rest long enough at a comfortable camp spot to earn it.

use serde::{Deserialize, Serialize};

use super::config::ComfortConfig;

/// Save id of the comfort state (`systems.extra["comfort"]`).
pub const COMFORT_SAVE_ID: &str = "comfort";

/// Longest buff a damaged save may keep (one day), so a broken file cannot keep it forever.
pub(super) const MAX_BUFF_SECONDS: f32 = 24.0 * 3600.0; // new: DECISIONS 2026-12-09 (V10 S4 save sanity clamp)
/// Longest rest progress a damaged save may keep.
pub(super) const MAX_REST_SECONDS: f32 = 3600.0; // new: DECISIONS 2026-12-09 (V10 S4 save sanity clamp)

/// What one comfort tick did, for the HUD and the toast.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComfortTick {
    /// Current comfort score (0 when not at camp).
    pub score: u32,
    /// How far the rest that starts the buff has come, 0..1.
    pub rest_fraction: f32,
    /// The Rested buff started on this tick.
    pub buff_started: bool,
    /// Seconds of Rested buff left.
    pub buff_seconds: f32,
}

/// Comfort score, rest progress and the Rested buff timer. Saved under "comfort".
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ComfortState {
    pub(super) score: u32,
    pub(super) rest_seconds: f32,
    pub(super) buff_seconds: f32,
}

impl ComfortState {
    /// The last comfort score (0 when the player is not at camp).
    pub fn score(&self) -> u32 {
        self.score
    }

    /// Seconds of Rested buff left (0 when not rested).
    pub fn buff_seconds(&self) -> f32 {
        self.buff_seconds
    }

    /// True while the Rested buff is active.
    pub fn is_rested(&self) -> bool {
        self.buff_seconds > 0.0
    }

    /// How far the rest that starts the buff has come, 0..1.
    pub fn rest_fraction(&self, cfg: &ComfortConfig) -> f32 {
        if cfg.rest_seconds <= 0.0 {
            return 0.0;
        }
        (self.rest_seconds / cfg.rest_seconds).clamp(0.0, 1.0)
    }

    /// One frame: score the spot, count rest time, start or run down the buff.
    ///
    /// Only a comfortable spot at camp counts (`at_camp` and `score > 0`), and rest
    /// only builds while `resting` (standing still). The buff runs down everywhere.
    pub fn tick(
        &mut self,
        dt: f32,
        at_camp: bool,
        resting: bool,
        score: u32,
        cfg: &ComfortConfig,
    ) -> ComfortTick {
        let dt = if dt.is_finite() { dt.max(0.0) } else { 0.0 };
        self.buff_seconds = (self.buff_seconds - dt).max(0.0);
        self.score = if at_camp { score.min(cfg.max_score) } else { 0 };

        let mut buff_started = false;
        if at_camp && resting && self.score > 0 {
            self.rest_seconds += dt;
            if self.rest_seconds >= cfg.rest_seconds {
                self.rest_seconds = 0.0;
                self.buff_seconds = cfg.buff.minutes.max(0.0) * 60.0;
                buff_started = true;
            }
        } else {
            self.rest_seconds = 0.0;
        }

        ComfortTick {
            score: self.score,
            rest_fraction: self.rest_fraction(cfg),
            buff_started,
            buff_seconds: self.buff_seconds,
        }
    }

    /// Stamina regen multiplier: the buff value while rested, 1.0 otherwise.
    pub fn stamina_regen_mult(&self, cfg: &ComfortConfig) -> f32 {
        if self.is_rested() {
            cfg.buff.stamina_regen_mult.max(1.0)
        } else {
            1.0
        }
    }

    /// Skill XP multiplier: the buff value while rested, 1.0 otherwise.
    pub fn xp_mult(&self, cfg: &ComfortConfig) -> f32 {
        if self.is_rested() {
            cfg.buff.xp_mult.max(1.0)
        } else {
            1.0
        }
    }

    /// `amount` scaled by the Rested XP multiplier.
    pub fn scale_xp(&self, amount: f32, cfg: &ComfortConfig) -> f32 {
        amount * self.xp_mult(cfg)
    }
}
