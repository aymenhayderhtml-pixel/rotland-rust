//! Seasons data (`data/seasons.json`): days per season and what each season does.

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;

use serde::Deserialize;

use crate::math::lerp;
use crate::weather::WeatherKind;

use super::calendar::{Season, season_fraction, season_of};

fn default_days_per_season() -> u32 {
    // data: seasons.json days_per_season
    7
}

fn default_snow_blend_days() -> f32 {
    // data: seasons.json snow_blend_days
    2.0
}

fn default_crop_growth() -> f32 {
    // data: seasons.json seasons[].crop_growth
    1.0
}

/// What one season does, from `data/seasons.json`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SeasonDef {
    /// Shown next to the HUD clock.
    pub name: String,
    /// Added to the ambient temperature in degrees Celsius.
    #[serde(default)]
    pub temp_offset_c: f32,
    /// Growth speed of crops (1 = normal, 0 = none in winter).
    #[serde(default = "default_crop_growth")]
    pub crop_growth: f32,
    /// Snow cover 0..1 in the middle of the season (it fades in and out at the edges).
    #[serde(default)]
    pub snow: f32,
    /// Multiplier per weather kind (`clear`, `rain`, ...): 0 removes it, 1 keeps it.
    #[serde(default)]
    pub weather_mult: HashMap<String, f32>,
}

impl Default for SeasonDef {
    fn default() -> Self {
        Self {
            name: String::new(),
            temp_offset_c: 0.0,
            crop_growth: 1.0,
            snow: 0.0,
            weather_mult: HashMap::new(),
        }
    }
}

#[derive(Debug, Deserialize)]
struct SeasonsFile {
    #[serde(default = "default_days_per_season")]
    days_per_season: u32,
    #[serde(default = "default_snow_blend_days")]
    snow_blend_days: f32,
    seasons: HashMap<String, SeasonDef>,
}

/// The whole of `data/seasons.json`: four seasons that drive temperature, weather, snow and crops.
#[derive(Debug, Clone, PartialEq)]
pub struct SeasonsData {
    days_per_season: u32,
    snow_blend_days: f32,
    seasons: [SeasonDef; Season::COUNT],
}

impl Default for SeasonsData {
    fn default() -> Self {
        Self {
            // data: seasons.json days_per_season
            days_per_season: 7,
            // data: seasons.json snow_blend_days
            snow_blend_days: 2.0,
            // Fallback with neutral effects: the season names only (the data file has the numbers).
            seasons: std::array::from_fn(|i| SeasonDef {
                name: Season::ALL[i].key().to_string(),
                ..SeasonDef::default()
            }),
        }
    }
}

impl SeasonsData {
    /// Loads `data/seasons.json` via `paths::repo_path`.
    pub fn load() -> Result<Self, String> {
        Self::load_from_file(paths::repo_path("data/seasons.json"))
    }

    /// Loads the seasons from an explicit file path.
    pub fn load_from_file(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and validates `data/seasons.json` text.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let file: SeasonsFile =
            serde_json::from_str(text).map_err(|e| format!("seasons.json: {e}"))?;
        if file.days_per_season == 0 {
            return Err("seasons.json: days_per_season must be at least 1".to_string());
        }
        if !file.snow_blend_days.is_finite() || file.snow_blend_days < 0.0 {
            return Err(format!(
                "seasons.json: bad snow_blend_days {}",
                file.snow_blend_days
            ));
        }
        let mut slots: [Option<SeasonDef>; Season::COUNT] = std::array::from_fn(|_| None);
        for (key, def) in file.seasons {
            let season = Season::from_key(&key)
                .ok_or_else(|| format!("seasons.json: unknown season '{key}'"))?;
            validate_season(&key, &def)?;
            slots[season.index()] = Some(def);
        }
        let missing: Vec<&str> = Season::ALL
            .iter()
            .enumerate()
            .filter(|(i, _)| slots[*i].is_none())
            .map(|(_, season)| season.key())
            .collect();
        if !missing.is_empty() {
            return Err(format!(
                "seasons.json: missing season(s): {}",
                missing.join(", ")
            ));
        }
        Ok(Self {
            days_per_season: file.days_per_season,
            snow_blend_days: file.snow_blend_days,
            seasons: slots.map(|slot| slot.unwrap_or_default()),
        })
    }

    /// Days in one season (a year is four of them).
    pub fn days_per_season(&self) -> u32 {
        self.days_per_season
    }

    /// Days over which snow fades in and out at the edges of a snowy season.
    pub fn snow_blend_days(&self) -> f32 {
        self.snow_blend_days
    }

    /// One season's definition.
    pub fn season(&self, season: Season) -> &SeasonDef {
        &self.seasons[season.index()]
    }

    /// The season of a 1-based game day.
    pub fn season_for_day(&self, day: i32) -> Season {
        season_of(day, self.days_per_season)
    }

    /// Added to the ambient temperature in degrees Celsius.
    pub fn temp_offset_c(&self, season: Season) -> f32 {
        self.season(season).temp_offset_c
    }

    /// Crop growth speed (0 = none).
    pub fn crop_growth(&self, season: Season) -> f32 {
        self.season(season).crop_growth.max(0.0)
    }

    /// Weight of one weather kind in `season` (1 = unchanged, 0 = never).
    pub fn weather_mult(&self, season: Season, kind: WeatherKind) -> f32 {
        self.season(season)
            .weather_mult
            .get(kind.key())
            .copied()
            .unwrap_or(1.0)
            .max(0.0)
    }

    /// All weather weights of `season`, indexed by `WeatherKind::index`.
    pub fn weather_weights(&self, season: Season) -> [f32; WeatherKind::COUNT] {
        std::array::from_fn(|i| self.weather_mult(season, WeatherKind::ALL[i]))
    }

    /// Snow cover 0..1 at `day_f` (a day number with the hour as a fraction). A snowy season
    /// fades in and out over `snow_blend_days`; every other season keeps its own value (0).
    pub fn snow_at(&self, season: Season, day_f: f32) -> f32 {
        let base = self.season(season).snow.clamp(0.0, 1.0);
        if base <= 0.0 {
            return 0.0;
        }
        let t = season_fraction(day_f, self.days_per_season);
        let per = self.days_per_season.max(1) as f32;
        let blend = (self.snow_blend_days / per).clamp(0.0, 0.5);
        if blend <= 0.0 {
            return base;
        }
        let ramp_in = (t / blend).clamp(0.0, 1.0);
        let ramp_out = ((1.0 - t) / blend).clamp(0.0, 1.0);
        lerp(0.0, base, ramp_in.min(ramp_out))
    }
}

fn validate_season(key: &str, def: &SeasonDef) -> Result<(), String> {
    if !def.temp_offset_c.is_finite() {
        return Err(format!(
            "seasons.json: season '{key}' temp_offset_c must be a number"
        ));
    }
    if !def.crop_growth.is_finite() || def.crop_growth < 0.0 {
        return Err(format!(
            "seasons.json: season '{key}' crop_growth must be >= 0"
        ));
    }
    if !(0.0..=1.0).contains(&def.snow) {
        return Err(format!(
            "seasons.json: season '{key}' snow must be 0..=1, got {}",
            def.snow
        ));
    }
    for (kind, mult) in &def.weather_mult {
        if WeatherKind::from_key(kind).is_none() {
            return Err(format!(
                "seasons.json: season '{key}' has unknown weather kind '{kind}'"
            ));
        }
        if !mult.is_finite() || *mult < 0.0 {
            return Err(format!(
                "seasons.json: season '{key}' weather_mult.{kind} must be >= 0"
            ));
        }
    }
    Ok(())
}

static CACHED: OnceLock<SeasonsData> = OnceLock::new();

/// The seasons data, loaded once from `data/seasons.json`. A broken file (or a missing repo)
/// falls back to the neutral defaults and prints a warning.
pub fn seasons_data() -> &'static SeasonsData {
    CACHED.get_or_init(|| {
        let loaded = paths::try_repo_path("data/seasons.json")
            .map_err(|e| e.to_string())
            .and_then(SeasonsData::load_from_file);
        match loaded {
            Ok(data) => data,
            Err(e) => {
                eprintln!("seasons: {e}; using the defaults");
                SeasonsData::default()
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> SeasonsData {
        SeasonsData::from_json(
            r#"{
                "days_per_season": 7,
                "snow_blend_days": 2.0,
                "seasons": {
                    "spring": { "name": "Spring", "temp_offset_c": 2.0, "crop_growth": 1.0, "snow": 0.0, "weather_mult": { "rain": 1.5, "snow": 0.0 } },
                    "summer": { "name": "Summer", "temp_offset_c": 6.0, "crop_growth": 1.2, "snow": 0.0, "weather_mult": { "snow": 0.0 } },
                    "autumn": { "name": "Autumn", "temp_offset_c": 0.0, "crop_growth": 0.8, "snow": 0.0, "weather_mult": { "rain": 1.2 } },
                    "winter": { "name": "Winter", "temp_offset_c": -10.0, "crop_growth": 0.0, "snow": 1.0, "weather_mult": { "snow": 2.0 } }
                }
            }"#,
        )
        .expect("sample seasons")
    }

    #[test]
    fn parses_all_four_seasons_and_their_numbers() {
        let data = sample();
        assert_eq!(data.days_per_season(), 7);
        assert_eq!(data.season(Season::Winter).name, "Winter");
        assert_eq!(data.temp_offset_c(Season::Winter), -10.0);
        assert_eq!(data.crop_growth(Season::Winter), 0.0);
        assert_eq!(data.crop_growth(Season::Summer), 1.2);
        assert_eq!(data.weather_mult(Season::Spring, WeatherKind::Rain), 1.5);
        assert_eq!(data.weather_mult(Season::Spring, WeatherKind::Fog), 1.0);
        assert_eq!(data.weather_mult(Season::Spring, WeatherKind::Snow), 0.0);
    }

    #[test]
    fn missing_season_is_an_error() {
        let err = SeasonsData::from_json(r#"{"seasons":{"spring":{"name":"Spring"}}}"#)
            .expect_err("must fail");
        assert!(err.contains("missing"), "{err}");
    }

    #[test]
    fn bad_numbers_are_errors() {
        let bad_snow = r#"{"seasons":{
            "spring":{"name":"Spring","snow":2.0},
            "summer":{"name":"Summer"},"autumn":{"name":"Autumn"},"winter":{"name":"Winter"}}}"#;
        assert!(SeasonsData::from_json(bad_snow).is_err());
        let bad_kind = r#"{"seasons":{
            "spring":{"name":"Spring","weather_mult":{"acid_rain":1.0}},
            "summer":{"name":"Summer"},"autumn":{"name":"Autumn"},"winter":{"name":"Winter"}}}"#;
        assert!(SeasonsData::from_json(bad_kind).is_err());
    }

    #[test]
    fn snow_fades_in_and_out_inside_a_snowy_season_only() {
        let data = sample();
        // Day 22 at 00:00 starts winter (day_f 21) with no snow, the middle is full, the end melts.
        assert_eq!(data.snow_at(Season::Winter, 21.0), 0.0);
        assert!((data.snow_at(Season::Winter, 24.5) - 1.0).abs() < 1e-6);
        assert_eq!(data.snow_at(Season::Winter, 28.0), 0.0);
        // The other seasons stay green even next to winter.
        assert_eq!(data.snow_at(Season::Spring, 28.5), 0.0);
        assert_eq!(data.snow_at(Season::Autumn, 20.5), 0.0);
    }

    #[test]
    fn weather_weights_cover_every_kind() {
        let weights = sample().weather_weights(Season::Summer);
        assert_eq!(weights.len(), WeatherKind::COUNT);
        assert_eq!(weights[WeatherKind::Snow.index()], 0.0);
        assert_eq!(weights[WeatherKind::Rain.index()], 1.0);
    }

    #[test]
    fn the_repo_data_file_loads() {
        let data = SeasonsData::load().expect("data/seasons.json must load");
        assert_eq!(data.days_per_season(), 7);
        assert_eq!(data.crop_growth(Season::Winter), 0.0);
        assert!(data.snow_at(Season::Winter, 24.5) > 0.9);
    }
}
