//! The weather kinds and their fallback metrics.

use serde::{Deserialize, Serialize};

/// Weather conditions supported across the world's biomes.
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WeatherKind {
    #[default]
    // new: DECISIONS 2026-11-25
    Clear = 0,
    // new: DECISIONS 2026-11-25
    Rain = 1,
    // new: DECISIONS 2026-11-25
    Snow = 2,
    // new: DECISIONS 2026-11-25
    Sandstorm = 3,
    // new: DECISIONS 2026-11-25
    Fog = 4,
    // new: DECISIONS 2026-12-06 (R88 storm front: heavy rain, strong wind, dark sky)
    Storm = 5,
}

impl WeatherKind {
    // new: DECISIONS 2026-12-06 (R88 adds Storm)
    pub const COUNT: usize = 6;

    // new: DECISIONS 2026-11-25
    pub const ALL: [WeatherKind; Self::COUNT] = [
        WeatherKind::Clear,
        WeatherKind::Rain,
        WeatherKind::Snow,
        WeatherKind::Sandstorm,
        WeatherKind::Fog,
        WeatherKind::Storm,
    ];

    pub const fn key(self) -> &'static str {
        match self {
            WeatherKind::Clear => "clear",
            WeatherKind::Rain => "rain",
            WeatherKind::Snow => "snow",
            WeatherKind::Sandstorm => "sandstorm",
            WeatherKind::Fog => "fog",
            WeatherKind::Storm => "storm",
        }
    }

    pub fn from_key(key: &str) -> Option<WeatherKind> {
        match key {
            "clear" => Some(WeatherKind::Clear),
            "rain" => Some(WeatherKind::Rain),
            "snow" => Some(WeatherKind::Snow),
            "sandstorm" => Some(WeatherKind::Sandstorm),
            "fog" => Some(WeatherKind::Fog),
            "storm" => Some(WeatherKind::Storm),
            _ => None,
        }
    }

    pub const fn index(self) -> usize {
        self as usize
    }

    /// Fallback `(fog_mult, visibility, noise_mask)` matching `data/weather.json`
    /// for reads before the first `update()` or immediately after deserialization.
    pub(super) const fn default_metrics(self) -> (f32, f32, f32) {
        match self {
            // data: weather.json clear
            WeatherKind::Clear => (1.0, 1.0, 0.0),
            // data: weather.json rain
            WeatherKind::Rain => (0.75, 0.8, 0.35),
            // data: weather.json snow
            WeatherKind::Snow => (0.6, 0.7, 0.2),
            // data: weather.json sandstorm
            WeatherKind::Sandstorm => (0.3, 0.4, 0.5),
            // data: weather.json fog
            WeatherKind::Fog => (0.4, 0.5, 0.1),
            // data: weather.json storm
            WeatherKind::Storm => (0.6, 0.5, 0.45),
        }
    }
}
