//! Weather state creation, forced weather, RNG and cached output refresh.

use std::f32::consts::TAU;

use glam::Vec2;

use crate::biome::BiomeId;
use crate::math::{lerp, smooth_step};
use crate::random::DotnetRandom;

use super::data::WeatherData;
use super::{CachedMetrics, CLEAR_DEFAULT_WIND, WeatherKind, WeatherState};

impl WeatherState {
    /// Creates a new weather simulation starting in clear weather from a deterministic seed.
    pub fn new(seed: i32) -> Self {
        let mut rng = DotnetRandom::new(seed);
        let wind_angle_rad = (rng.next_double() as f32) * TAU;
        let wind_drift_phase = (rng.next_double() as f32) * TAU;
        // new: DECISIONS 2026-11-25
        let wind_drift_sign = if rng.next_double() < 0.5 { -1.0 } else { 1.0 };
        let wind = Vec2::new(wind_angle_rad.cos(), wind_angle_rad.sin()) * CLEAR_DEFAULT_WIND;

        Self {
            kind: WeatherKind::Clear,
            // new: DECISIONS 2026-11-25
            intensity: 1.0,
            wind,
            seed,
            // new: DECISIONS 2026-11-25
            rng_calls: 3,
            phase: super::TransitionPhase::Steady,
            // new: DECISIONS 2026-11-25
            fade_t: 1.0,
            spell_remaining: None,
            wind_angle_rad,
            wind_drift_phase,
            wind_drift_sign,
            rng: Some(rng),
            cached_metrics: None,
        }
    }

    /// Forces the weather state to a specific kind and intensity (for CLI flags or tests).
    pub fn set_weather(&mut self, kind: WeatherKind, intensity: f32, data: &WeatherData) {
        self.kind = kind;
        self.fade_t = intensity.clamp(0.0, 1.0);
        self.phase = super::TransitionPhase::Steady;
        self.spell_remaining = Some(self.roll_spell_seconds(data));
        self.refresh_outputs(data);
    }

    pub(super) fn refresh_outputs(&mut self, data: &WeatherData) {
        self.fade_t = self.fade_t.clamp(0.0, 1.0);
        self.intensity = smooth_step(0.0, 1.0, self.fade_t).clamp(0.0, 1.0);

        let clear = data.kind(WeatherKind::Clear);
        let current = data.kind(self.kind);
        let speed = current.wind * self.intensity;
        self.wind = Vec2::new(self.wind_angle_rad.cos(), self.wind_angle_rad.sin()) * speed;

        self.cached_metrics = Some(CachedMetrics {
            kind: self.kind,
            clear_fog_mult: clear.fog_mult,
            clear_visibility: clear.visibility,
            clear_noise_mask: clear.noise_mask,
            kind_fog_mult: current.fog_mult,
            kind_visibility: current.visibility,
            kind_noise_mask: current.noise_mask,
        });
    }

    pub(super) fn next_f32(&mut self) -> f32 {
        let rng = self.rng.get_or_insert_with(|| {
            let mut r = DotnetRandom::new(self.seed);
            for _ in 0..self.rng_calls {
                let _ = r.next_double();
            }
            r
        });
        self.rng_calls = self.rng_calls.saturating_add(1);
        rng.next_double() as f32
    }

    pub(super) fn roll_spell_seconds(&mut self, data: &WeatherData) -> f32 {
        let t = self.next_f32();
        lerp(data.min_spell_seconds, data.max_spell_seconds, t)
    }

    pub(super) fn pick_for_biome(&mut self, biome: BiomeId, data: &WeatherData) -> WeatherKind {
        let weights = data.biome_weights(biome);
        let total: f32 = weights.iter().map(|entry| entry.weight).sum();
        if total <= 0.0 {
            return WeatherKind::Clear;
        }
        let mut roll = self.next_f32() * total;
        for entry in weights {
            roll -= entry.weight;
            if roll < 0.0 {
                return entry.kind;
            }
        }
        weights
            .last()
            .map_or(WeatherKind::Clear, |entry| entry.kind)
    }
}
