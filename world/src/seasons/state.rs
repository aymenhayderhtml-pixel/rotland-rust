//! The running season state: the season from the clock, the snow cover, and its save entry.

use serde_json::Value;

use crate::weather::WeatherKind;

use super::calendar::Season;
use super::config::SeasonsData;

/// Save key of the season state in `systems.extra`.
pub const SAVE_ID: &str = "seasons";

// new: DECISIONS 2026-12-09 (a game day is 24 hours, the same as the clock)
const HOURS_PER_DAY: f32 = 24.0;

/// The current season and the snow cover it brings.
#[derive(Debug, Clone, PartialEq)]
pub struct SeasonsState {
    data: SeasonsData,
    season: Season,
    snow: f32,
}

impl Default for SeasonsState {
    fn default() -> Self {
        Self::new(SeasonsData::default())
    }
}

impl SeasonsState {
    /// A season state at the start of the first day.
    pub fn new(data: SeasonsData) -> Self {
        let mut state = Self {
            season: data.season_for_day(1),
            data,
            snow: 0.0,
        };
        state.update(1, 0.0);
        state
    }

    /// A season state with the data of `data/seasons.json` (loaded once).
    pub fn from_cached() -> Self {
        Self::new(super::config::seasons_data().clone())
    }

    /// Follows the clock. Returns true when the season changed.
    pub fn update(&mut self, day: i32, hour: f32) -> bool {
        let season = self.data.season_for_day(day);
        let changed = season != self.season;
        self.season = season;
        let hour = if hour.is_finite() {
            hour.clamp(0.0, HOURS_PER_DAY)
        } else {
            0.0
        };
        let day_f = (day.max(1) - 1) as f32 + hour / HOURS_PER_DAY;
        self.snow = self.data.snow_at(season, day_f);
        changed
    }

    /// The season now.
    pub fn season(&self) -> Season {
        self.season
    }

    /// The season's display name (shown next to the HUD clock).
    pub fn season_name(&self) -> &str {
        &self.data.season(self.season).name
    }

    /// Snow cover now, 0..1.
    pub fn snow(&self) -> f32 {
        self.snow
    }

    /// Added to the ambient temperature in degrees Celsius.
    pub fn temp_offset_c(&self) -> f32 {
        self.data.temp_offset_c(self.season)
    }

    /// Crop growth speed (0 = none in winter).
    pub fn crop_growth(&self) -> f32 {
        self.data.crop_growth(self.season)
    }

    /// Weather weight per kind for the season.
    pub fn weather_weights(&self) -> [f32; WeatherKind::COUNT] {
        self.data.weather_weights(self.season)
    }

    /// The season state as saved in `systems.extra["seasons"]`.
    pub fn to_save(&self) -> Value {
        serde_json::json!({ "season": self.season.key(), "snow": self.snow })
    }

    /// Reads a saved season state (absent in old saves: the clock decides it).
    pub fn from_save(&mut self, saved: Option<&Value>) {
        let Some(saved) = saved else {
            return;
        };
        if let Some(season) = saved
            .get("season")
            .and_then(Value::as_str)
            .and_then(Season::from_key)
        {
            self.season = season;
        }
        if let Some(snow) = saved.get("snow").and_then(Value::as_f64) {
            self.snow = (snow as f32).clamp(0.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> SeasonsState {
        let json = r#"{
            "days_per_season": 7,
            "seasons": {
                "spring": { "name": "Spring" },
                "summer": { "name": "Summer" },
                "autumn": { "name": "Autumn" },
                "winter": { "name": "Winter", "temp_offset_c": -10.0, "crop_growth": 0.0, "snow": 1.0 }
            }
        }"#;
        SeasonsState::new(SeasonsData::from_json(json).expect("test seasons"))
    }

    #[test]
    fn the_season_follows_the_clock() {
        let mut s = state();
        assert_eq!(s.season(), Season::Spring);
        assert!(s.update(8, 12.0));
        assert_eq!(s.season(), Season::Summer);
        assert!(!s.update(9, 12.0));
        assert_eq!(s.season(), Season::Summer);
    }

    #[test]
    fn winter_has_snow_cold_and_no_crops() {
        let mut s = state();
        s.update(25, 12.0);
        assert_eq!(s.season(), Season::Winter);
        assert_eq!(s.season_name(), "Winter");
        assert_eq!(s.temp_offset_c(), -10.0);
        assert_eq!(s.crop_growth(), 0.0);
        assert!(s.snow() > 0.9);
    }

    #[test]
    fn save_round_trips_the_season() {
        let mut s = state();
        s.update(25, 12.0);
        let saved = s.to_save();
        let mut other = state();
        other.from_save(Some(&saved));
        assert_eq!(other.season(), Season::Winter);
        assert_eq!(other.snow(), s.snow());
        // An old save has no key: nothing changes.
        let before = other.season();
        other.from_save(None);
        assert_eq!(other.season(), before);
    }
}
