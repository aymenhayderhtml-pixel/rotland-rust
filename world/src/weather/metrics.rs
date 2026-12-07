//! Fog, visibility and noise-mask outputs.

use crate::math::lerp;

use super::{WeatherKind, WeatherState};

impl WeatherState {
    /// Fog distance multiplier blended between clear (`1.0`) and the current kind by `intensity`.
    pub fn fog_mult(&self) -> f32 {
        let (clear_fog, _, _, kind_fog, _, _) = self.active_metrics();
        lerp(clear_fog, kind_fog, self.intensity.clamp(0.0, 1.0))
    }

    /// Sight range multiplier (`0.0..=1.0`) blended between clear and the current kind by `intensity`.
    pub fn visibility(&self) -> f32 {
        let (_, clear_vis, _, _, kind_vis, _) = self.active_metrics();
        lerp(clear_vis, kind_vis, self.intensity.clamp(0.0, 1.0))
    }

    /// Acoustic masking factor (`0.0..=1.0`) blended between clear and the current kind by `intensity`.
    pub fn noise_mask(&self) -> f32 {
        let (_, _, clear_noise, _, _, kind_noise) = self.active_metrics();
        lerp(clear_noise, kind_noise, self.intensity.clamp(0.0, 1.0))
    }

    fn active_metrics(&self) -> (f32, f32, f32, f32, f32, f32) {
        if let Some(cached) = self.cached_metrics
            && cached.kind == self.kind
        {
            return (
                cached.clear_fog_mult,
                cached.clear_visibility,
                cached.clear_noise_mask,
                cached.kind_fog_mult,
                cached.kind_visibility,
                cached.kind_noise_mask,
            );
        }
        let (clear_fog, clear_vis, clear_noise) = WeatherKind::Clear.default_metrics();
        let (kind_fog, kind_vis, kind_noise) = self.kind.default_metrics();
        (
            clear_fog, clear_vis, clear_noise, kind_fog, kind_vis, kind_noise,
        )
    }
}
