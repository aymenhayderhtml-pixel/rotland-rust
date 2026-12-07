//! Advancing the weather simulation by game time.

use std::f32::consts::TAU;

use crate::biome::BiomeId;
use crate::math::smooth_step;

use super::data::WeatherData;
use super::{
    FADE_TIME_EPSILON, MAX_TRANSITION_STEPS, SECONDS_PER_MINUTE, SYNC_EPSILON, TransitionPhase,
    WIND_DRIFT_MAX_DEG_PER_MIN, WIND_DRIFT_MIN_FACTOR, WIND_DRIFT_PHASE_PERIOD_SECONDS,
    WeatherState,
};

impl WeatherState {
    /// Advances the weather simulation by `dt_game_seconds` inside `biome`.
    pub fn update(&mut self, dt_game_seconds: f32, biome: BiomeId, data: &WeatherData) {
        let expected_intensity = smooth_step(0.0, 1.0, self.fade_t);
        if (expected_intensity - self.intensity).abs() > SYNC_EPSILON {
            self.fade_t = self.intensity.clamp(0.0, 1.0);
        }

        if self.spell_remaining.is_none() {
            self.spell_remaining = Some(self.roll_spell_seconds(data));
        }

        if !dt_game_seconds.is_finite() || dt_game_seconds <= 0.0 {
            self.refresh_outputs(data);
            return;
        }

        self.enforce_biome_rules(biome, data);

        let mut remaining_dt = dt_game_seconds;
        let mut steps = 0_u32;
        while remaining_dt > 0.0 && steps < MAX_TRANSITION_STEPS {
            steps += 1;
            match self.phase {
                TransitionPhase::Steady => {
                    let spell_left = self.spell_remaining.unwrap_or(0.0).max(0.0);
                    if remaining_dt < spell_left {
                        self.spell_remaining = Some(spell_left - remaining_dt);
                        remaining_dt = 0.0;
                    } else {
                        remaining_dt -= spell_left;
                        let next = self.pick_for_biome(biome, data);
                        if next == self.kind {
                            self.spell_remaining = Some(self.roll_spell_seconds(data));
                        } else {
                            self.phase = TransitionPhase::FadingOut { next };
                        }
                    }
                }
                TransitionPhase::FadingOut { next } => {
                    if data.fade_seconds <= 0.0 {
                        self.finish_fade_out(next, data);
                    } else {
                        let time_to_zero = self.fade_t * data.fade_seconds;
                        if remaining_dt + FADE_TIME_EPSILON < time_to_zero {
                            self.fade_t =
                                (self.fade_t - remaining_dt / data.fade_seconds).max(0.0);
                            remaining_dt = 0.0;
                        } else {
                            remaining_dt = (remaining_dt - time_to_zero).max(0.0);
                            self.finish_fade_out(next, data);
                        }
                    }
                }
                TransitionPhase::FadingIn => {
                    if data.fade_seconds <= 0.0 {
                        self.fade_t = 1.0;
                        self.phase = TransitionPhase::Steady;
                    } else {
                        let time_to_one = (1.0 - self.fade_t) * data.fade_seconds;
                        if remaining_dt + FADE_TIME_EPSILON < time_to_one {
                            self.fade_t =
                                (self.fade_t + remaining_dt / data.fade_seconds).min(1.0);
                            remaining_dt = 0.0;
                        } else {
                            remaining_dt = (remaining_dt - time_to_one).max(0.0);
                            self.fade_t = 1.0;
                            self.phase = TransitionPhase::Steady;
                        }
                    }
                }
            }
        }

        let phase_step = (TAU / WIND_DRIFT_PHASE_PERIOD_SECONDS) * dt_game_seconds;
        self.wind_drift_phase = (self.wind_drift_phase + phase_step).rem_euclid(TAU);
        // new: DECISIONS 2026-11-25
        let wave = 0.5 + 0.5 * self.wind_drift_phase.sin();
        let drift_factor = WIND_DRIFT_MIN_FACTOR + (1.0 - WIND_DRIFT_MIN_FACTOR) * wave;
        let max_drift_rad_per_sec = WIND_DRIFT_MAX_DEG_PER_MIN.to_radians() / SECONDS_PER_MINUTE;
        let drift_rate = max_drift_rad_per_sec * drift_factor * self.wind_drift_sign;
        self.wind_angle_rad = (self.wind_angle_rad + drift_rate * dt_game_seconds).rem_euclid(TAU);

        self.refresh_outputs(data);
    }

    fn enforce_biome_rules(&mut self, biome: BiomeId, data: &WeatherData) {
        let current_allowed = data.biome_allows(biome, self.kind);
        match self.phase {
            TransitionPhase::Steady | TransitionPhase::FadingIn => {
                if !current_allowed {
                    let next = self.pick_for_biome(biome, data);
                    self.phase = TransitionPhase::FadingOut { next };
                }
            }
            TransitionPhase::FadingOut { next } => {
                if !data.biome_allows(biome, next) {
                    let replacement = self.pick_for_biome(biome, data);
                    if current_allowed && replacement == self.kind {
                        self.phase = TransitionPhase::FadingIn;
                    } else {
                        self.phase = TransitionPhase::FadingOut { next: replacement };
                    }
                }
            }
        }
    }

    fn finish_fade_out(&mut self, next: super::WeatherKind, data: &WeatherData) {
        self.kind = next;
        self.fade_t = 0.0;
        self.spell_remaining = Some(self.roll_spell_seconds(data));
        // new: DECISIONS 2026-11-25
        self.wind_drift_sign = if self.next_f32() < 0.5 { -1.0 } else { 1.0 };
        self.phase = TransitionPhase::FadingIn;
    }
}
