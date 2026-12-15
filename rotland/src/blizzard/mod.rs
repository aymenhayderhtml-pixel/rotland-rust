//! Winter blizzard rules: heavy snow or storm in winter sharpens fog, wind chill,
//! zombie blindness, sprint stamina drain, and fires a one-shot HUD notice.

mod config;

pub use config::BlizzardConfig;
use world::seasons::Season;
use world::weather::WeatherKind;

/// Returns `0.0..=1.0` blizzard strength for the current weather and season.
///
/// Only `Season::Winter` can produce a blizzard: either `WeatherKind::Snow` at
/// `intensity >= snow_intensity_threshold` or `WeatherKind::Storm` at
/// `intensity >= storm_min_intensity`.
pub fn blizzard_strength(kind: WeatherKind, intensity: f32, season: Season) -> f32 {
    blizzard_strength_with(BlizzardConfig::cached(), kind, intensity, season)
}

/// Pure blizzard strength evaluation against an explicit [`BlizzardConfig`].
pub fn blizzard_strength_with(
    cfg: &BlizzardConfig,
    kind: WeatherKind,
    intensity: f32,
    season: Season,
) -> f32 {
    if season != Season::Winter || !intensity.is_finite() {
        return 0.0;
    }
    let intensity = intensity.clamp(0.0, 1.0);
    match kind {
        WeatherKind::Snow if intensity >= cfg.snow_intensity_threshold => intensity,
        WeatherKind::Storm if intensity >= cfg.storm_min_intensity && intensity > 0.0 => intensity,
        _ => 0.0,
    }
}

/// Factor applied to `WeatherLight::fog_mult` for a given blizzard strength (`0..=1`).
pub fn fog_mult_scale(strength: f32) -> f32 {
    lerp(1.0, BlizzardConfig::cached().fog_mult_at_full, clamp_unit(strength))
}

/// Extra outdoor ambient chill in degrees Celsius for a given blizzard strength (`0..=1`).
pub fn ambient_chill_c(strength: f32) -> f32 {
    BlizzardConfig::cached().ambient_chill_c_at_full * clamp_unit(strength)
}

/// Cooling rate multiplier (`>= 1.0`) applied outdoors while cooling down in a blizzard.
pub fn cold_rate_mult(strength: f32) -> f32 {
    lerp(1.0, BlizzardConfig::cached().cold_rate_mult_at_full, clamp_unit(strength))
}

/// Multiplier (`<= 1.0`) on zombie notice sight visibility during a blizzard.
pub fn zombie_notice_scale(strength: f32) -> f32 {
    lerp(1.0, BlizzardConfig::cached().zombie_notice_scale_at_full, clamp_unit(strength))
}

/// Multiplier (`>= 1.0`) on player sprint stamina cost per second during a blizzard.
pub fn sprint_cost_mult(strength: f32) -> f32 {
    lerp(1.0, BlizzardConfig::cached().sprint_cost_mult_at_full, clamp_unit(strength))
}

/// Runtime tracker for current blizzard strength and the one-shot start notice.
#[derive(Debug, Clone, Default)]
pub struct BlizzardState {
    strength: f32,
    active: bool,
    started_notice: bool,
}

impl BlizzardState {
    /// Updates blizzard strength from the current weather and season, queuing a one-shot
    /// notice on transitions from inactive to active.
    pub fn update(&mut self, kind: WeatherKind, intensity: f32, season: Season) {
        let strength = blizzard_strength(kind, intensity, season);
        let now_active = strength > 0.0;
        if now_active && !self.active {
            self.started_notice = true;
        }
        self.active = now_active;
        self.strength = strength;
    }

    /// Resets active state when no weather controller is present.
    pub fn clear(&mut self) {
        self.strength = 0.0;
        self.active = false;
        self.started_notice = false;
    }

    /// Current blizzard strength (`0.0` when inactive, up to `1.0`).
    pub fn strength(&self) -> f32 {
        self.strength
    }

    /// Consumes the pending `"Blizzard"` start notice flag, returning `true` once per start.
    pub fn take_started_notice(&mut self) -> bool {
        std::mem::take(&mut self.started_notice)
    }
}

fn clamp_unit(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_cfg() -> BlizzardConfig {
        BlizzardConfig::default()
    }

    #[test]
    fn non_winter_seasons_never_trigger_blizzard() {
        let cfg = test_cfg();
        for season in [Season::Spring, Season::Summer, Season::Autumn] {
            assert_eq!(blizzard_strength_with(&cfg, WeatherKind::Snow, 1.0, season), 0.0);
            assert_eq!(blizzard_strength_with(&cfg, WeatherKind::Storm, 1.0, season), 0.0);
        }
    }

    #[test]
    fn winter_heavy_snow_and_storm_trigger_blizzard() {
        let cfg = test_cfg();
        assert_eq!(
            blizzard_strength_with(&cfg, WeatherKind::Snow, 0.74, Season::Winter),
            0.0
        );
        assert_eq!(
            blizzard_strength_with(&cfg, WeatherKind::Snow, 0.75, Season::Winter),
            0.75
        );
        assert_eq!(
            blizzard_strength_with(&cfg, WeatherKind::Snow, 1.0, Season::Winter),
            1.0
        );
        assert_eq!(
            blizzard_strength_with(&cfg, WeatherKind::Storm, 0.0, Season::Winter),
            0.0
        );
        assert_eq!(
            blizzard_strength_with(&cfg, WeatherKind::Storm, 0.6, Season::Winter),
            0.6
        );
        assert_eq!(
            blizzard_strength_with(&cfg, WeatherKind::Clear, 1.0, Season::Winter),
            0.0
        );
        assert_eq!(
            blizzard_strength_with(&cfg, WeatherKind::Rain, 1.0, Season::Winter),
            0.0
        );
        assert_eq!(
            blizzard_strength_with(&cfg, WeatherKind::Snow, f32::NAN, Season::Winter),
            0.0
        );
    }

    #[test]
    fn effect_curves_are_neutral_at_zero_and_full_at_one() {
        assert_eq!(fog_mult_scale(0.0), 1.0);
        assert!(fog_mult_scale(1.0) < 0.5);
        assert_eq!(ambient_chill_c(0.0), 0.0);
        assert!(ambient_chill_c(1.0) > 0.0);
        assert_eq!(cold_rate_mult(0.0), 1.0);
        assert!(cold_rate_mult(1.0) > 1.0);
        assert_eq!(zombie_notice_scale(0.0), 1.0);
        assert!(zombie_notice_scale(1.0) < 1.0);
        assert_eq!(sprint_cost_mult(0.0), 1.0);
        assert!(sprint_cost_mult(1.0) > 1.0);
    }

    #[test]
    fn blizzard_state_notifies_once_per_start() {
        let mut state = BlizzardState::default();
        state.update(WeatherKind::Snow, 0.5, Season::Winter);
        assert!(!state.take_started_notice());

        state.update(WeatherKind::Snow, 0.85, Season::Winter);
        assert!(state.take_started_notice());
        assert!(!state.take_started_notice());

        // Still running (even switching directly into winter storm) -> no repeat notice
        state.update(WeatherKind::Storm, 0.9, Season::Winter);
        assert!(!state.take_started_notice());

        // Clears then starts again -> notifies once more
        state.update(WeatherKind::Clear, 0.0, Season::Winter);
        assert_eq!(state.strength(), 0.0);
        assert!(!state.take_started_notice());

        state.update(WeatherKind::Storm, 0.5, Season::Winter);
        assert!(state.take_started_notice());
    }

    #[test]
    fn data_json_parses_and_validates() {
        let cfg = BlizzardConfig::load().expect("data/blizzard.json should parse");
        assert!(cfg.snow_intensity_threshold > 0.5);
        assert!(BlizzardConfig::from_json(r#"{"fog_mult_at_full": -0.1}"#).is_err());
        assert!(BlizzardConfig::from_json(r#"{"sprint_cost_mult_at_full": 0.5}"#).is_err());
    }
}
