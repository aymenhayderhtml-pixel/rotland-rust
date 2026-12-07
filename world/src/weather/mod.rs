//! Weather simulation: kinds, transitions, metrics and the saveable state.
//!
//! Split by topic; the public API stays reachable as `crate::weather::X`.

use std::f32::consts::TAU;

use glam::Vec2;
use serde::{Deserialize, Serialize};

use crate::random::DotnetRandom;

mod follow; // new: R88 front-driven kind and intensity
mod kind;
mod metrics;
mod state;
mod transition;

pub mod data;
pub mod front; // new: R88 storm fronts (data/weather_fronts.json)

pub use data::{WeatherData, WeatherKindDef, WeatherWeight};
pub use kind::WeatherKind;

// data: weather.json kinds.clear.wind
const CLEAR_DEFAULT_WIND: f32 = 1.0;
// new: DECISIONS 2026-11-25
const WIND_DRIFT_MAX_DEG_PER_MIN: f32 = 4.0;
// new: DECISIONS 2026-11-25
const WIND_DRIFT_MIN_FACTOR: f32 = 0.5;
// new: DECISIONS 2026-11-25
const WIND_DRIFT_PHASE_PERIOD_SECONDS: f32 = 600.0;
// new: DECISIONS 2026-11-25
const SECONDS_PER_MINUTE: f32 = 60.0;
// new: DECISIONS 2026-11-25
const FADE_TIME_EPSILON: f32 = 1e-4;
// new: DECISIONS 2026-11-25
const SYNC_EPSILON: f32 = 1e-4;
// new: DECISIONS 2026-11-25
const MAX_TRANSITION_STEPS: u32 = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum TransitionPhase {
    #[default]
    Steady,
    FadingOut {
        next: WeatherKind,
    },
    FadingIn,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct CachedMetrics {
    kind: WeatherKind,
    clear_fog_mult: f32,
    clear_visibility: f32,
    clear_noise_mask: f32,
    kind_fog_mult: f32,
    kind_visibility: f32,
    kind_noise_mask: f32,
}

/// Deterministic, saveable weather simulation driven by biome weather tables.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeatherState {
    pub kind: WeatherKind,
    /// Eased weather intensity in `0.0..=1.0`.
    pub intensity: f32,
    /// Horizontal wind velocity (m/s, XZ plane).
    pub wind: Vec2,
    seed: i32,
    rng_calls: u64,
    phase: TransitionPhase,
    fade_t: f32,
    spell_remaining: Option<f32>,
    wind_angle_rad: f32,
    wind_drift_phase: f32,
    wind_drift_sign: f32,
    #[serde(skip)]
    rng: Option<DotnetRandom>,
    #[serde(skip)]
    cached_metrics: Option<CachedMetrics>,
}
