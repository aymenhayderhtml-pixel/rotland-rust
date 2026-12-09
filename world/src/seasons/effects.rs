//! What a season does to the other systems: a temperature offset and a weather weight.

use crate::weather::WeatherKind;

/// Adds the season's temperature offset to an ambient temperature in degrees Celsius.
pub fn temperature_offset(ambient_c: f32, offset_c: f32) -> f32 {
    ambient_c + offset_c
}

/// Scales one weather kind by the season's weights: a kind the season never brings becomes
/// clear sky at full intensity; the others keep the kind with a scaled intensity.
pub fn adjust_weather(
    weights: &[f32; WeatherKind::COUNT],
    kind: WeatherKind,
    intensity: f32,
) -> (WeatherKind, f32) {
    if kind == WeatherKind::Clear {
        return (WeatherKind::Clear, 1.0);
    }
    let mult = weights.get(kind.index()).copied().unwrap_or(1.0).max(0.0);
    if mult <= 0.0 {
        (WeatherKind::Clear, 1.0)
    } else {
        (kind, (intensity * mult.min(1.0)).clamp(0.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temperature_offset_adds_the_season() {
        assert_eq!(temperature_offset(18.0, -10.0), 8.0);
        assert_eq!(temperature_offset(18.0, 0.0), 18.0);
    }

    #[test]
    fn a_kind_the_season_never_brings_becomes_clear() {
        let mut weights = [1.0; WeatherKind::COUNT];
        weights[WeatherKind::Snow.index()] = 0.0;
        assert_eq!(
            adjust_weather(&weights, WeatherKind::Snow, 0.8),
            (WeatherKind::Clear, 1.0)
        );
        assert_eq!(
            adjust_weather(&weights, WeatherKind::Rain, 0.8),
            (WeatherKind::Rain, 0.8)
        );
    }

    #[test]
    fn a_heavier_season_weight_never_pushes_intensity_over_one() {
        let mut weights = [1.0; WeatherKind::COUNT];
        weights[WeatherKind::Snow.index()] = 2.5;
        assert_eq!(
            adjust_weather(&weights, WeatherKind::Snow, 0.8),
            (WeatherKind::Snow, 0.8)
        );
        assert_eq!(
            adjust_weather(&weights, WeatherKind::Snow, 2.0),
            (WeatherKind::Snow, 1.0)
        );
    }

    #[test]
    fn clear_sky_stays_full_whatever_its_weight() {
        let mut weights = [1.0; WeatherKind::COUNT];
        weights[WeatherKind::Clear.index()] = 0.5;
        assert_eq!(
            adjust_weather(&weights, WeatherKind::Clear, 0.4),
            (WeatherKind::Clear, 1.0)
        );
    }
}
