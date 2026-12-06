//! R88: the storm-front schedule drives the weather. The kind and intensity are set every frame and
//! the wind turns to the front's direction; the random spell timers are not used in this mode.
//! The slow wind drift keeps running exactly as in `update`.

use super::{
    SECONDS_PER_MINUTE, TAU, TransitionPhase, WIND_DRIFT_MAX_DEG_PER_MIN, WIND_DRIFT_MIN_FACTOR,
    WIND_DRIFT_PHASE_PERIOD_SECONDS, WeatherData, WeatherKind, WeatherState,
};

impl WeatherState {
    /// Sets the weather to a front's `kind` and `intensity` (0..1). `wind_angle` (radians) turns the
    /// wind when `Some`. `dt_game_seconds` advances the wind drift.
    pub fn follow_front(
        &mut self,
        kind: WeatherKind,
        intensity: f32,
        wind_angle: Option<f32>,
        dt_game_seconds: f32,
        data: &WeatherData,
    ) {
        self.kind = kind;
        self.phase = TransitionPhase::Steady;
        self.fade_t = intensity.clamp(0.0, 1.0);
        if let Some(angle) = wind_angle {
            self.wind_angle_rad = angle.rem_euclid(TAU);
        }
        if dt_game_seconds.is_finite() && dt_game_seconds > 0.0 {
            let phase_step = (TAU / WIND_DRIFT_PHASE_PERIOD_SECONDS) * dt_game_seconds;
            self.wind_drift_phase = (self.wind_drift_phase + phase_step).rem_euclid(TAU);
            let wave = 0.5 + 0.5 * self.wind_drift_phase.sin();
            let drift_factor = WIND_DRIFT_MIN_FACTOR + (1.0 - WIND_DRIFT_MIN_FACTOR) * wave;
            let max_rad_per_sec = WIND_DRIFT_MAX_DEG_PER_MIN.to_radians() / SECONDS_PER_MINUTE;
            let rate = max_rad_per_sec * drift_factor * self.wind_drift_sign;
            self.wind_angle_rad = (self.wind_angle_rad + rate * dt_game_seconds).rem_euclid(TAU);
        }
        self.refresh_outputs(data);
    }
}
