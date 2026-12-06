//! The wetness of the world (0 dry .. 1 soaked). Pure: rain raises it, sun and dark lower it.

use world::weather::WeatherKind;

use super::config::WetnessConfig;

/// How hard the sky is raining for the wetness model (0..1). Rain and storms count; snow and
/// sandstorms do not wet the ground.
pub fn rain_strength(cfg: &WetnessConfig, kind: WeatherKind, intensity: f32) -> f32 {
    let i = intensity.clamp(0.0, 1.0);
    match kind {
        WeatherKind::Rain => i,
        WeatherKind::Storm => (i * cfg.storm_rate_mul).min(1.5),
        _ => 0.0,
    }
}

/// Wetness of the ground, 0..1.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Wetness {
    value: f32,
}

impl Wetness {
    /// Dry ground.
    pub fn dry() -> Self {
        Self { value: 0.0 }
    }

    /// Current wetness, 0..1.
    pub fn value(&self) -> f32 {
        self.value
    }

    /// Sets the wetness (clamped to 0..1). Used by scenes and tests.
    pub fn set(&mut self, value: f32) {
        self.value = if value.is_finite() { value.clamp(0.0, 1.0) } else { 0.0 };
    }

    /// Advances by `dt` game seconds. `rain` is 0..1 (see `rain_strength`); `sunny` is daylight.
    pub fn step(&mut self, dt: f32, rain: f32, sunny: bool, cfg: &WetnessConfig) {
        if !dt.is_finite() || dt <= 0.0 {
            return;
        }
        if rain > 0.0 {
            self.value += cfg.rain_rate_per_s * rain.min(1.5) * dt;
        } else {
            let dry = if sunny { cfg.dry_sun_per_s } else { cfg.dry_dark_per_s };
            self.value -= dry * dt;
        }
        self.value = self.value.clamp(0.0, 1.0);
    }

    /// The wet look: how much to darken the ground (0 dry .. `wet_look_darken` soaked).
    pub fn darken(&self, cfg: &WetnessConfig) -> f32 {
        self.value * cfg.wet_look_darken
    }
}
