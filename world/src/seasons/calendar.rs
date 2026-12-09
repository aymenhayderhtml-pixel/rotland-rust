//! Season calendar math: a year is four seasons of `days_per_season` game days.

use serde::{Deserialize, Serialize};

/// The four seasons of the year, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Season {
    #[default]
    Spring,
    Summer,
    Autumn,
    Winter,
}

impl Season {
    /// How many seasons a year has.
    pub const COUNT: usize = 4;

    /// All seasons in year order.
    pub const ALL: [Season; Self::COUNT] = [
        Season::Spring,
        Season::Summer,
        Season::Autumn,
        Season::Winter,
    ];

    /// Position in the year (0 spring .. 3 winter).
    pub const fn index(self) -> usize {
        self as usize
    }

    /// The data key (`"spring"` .. `"winter"`).
    pub const fn key(self) -> &'static str {
        match self {
            Season::Spring => "spring",
            Season::Summer => "summer",
            Season::Autumn => "autumn",
            Season::Winter => "winter",
        }
    }

    /// The season for a data key, if it is one.
    pub fn from_key(key: &str) -> Option<Season> {
        Season::ALL.into_iter().find(|season| season.key() == key)
    }
}

/// Zero-based day of the year for a 1-based game day (day 1 is 0; day 0 or less counts as day 1).
pub fn year_day(day: i32) -> i64 {
    day.max(1) as i64 - 1
}

/// Index of the season (0..4) that `day` falls in.
pub fn season_index(day: i32, days_per_season: u32) -> usize {
    let per = days_per_season.max(1) as i64;
    ((year_day(day) / per) % Season::COUNT as i64) as usize
}

/// The season that `day` falls in.
pub fn season_of(day: i32, days_per_season: u32) -> Season {
    Season::ALL[season_index(day, days_per_season)]
}

/// How far `day_f` is through its season, `0..1`. `day_f` is a day number with the hour as a
/// fraction (day 1 at 00:00 = 0.0, the same as the storm fronts).
pub fn season_fraction(day_f: f32, days_per_season: u32) -> f32 {
    let per = days_per_season.max(1) as f32;
    let day = if day_f.is_finite() {
        day_f.max(0.0)
    } else {
        0.0
    };
    (day % per) / per
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_seasons_of_seven_days_cycle() {
        let per = 7;
        assert_eq!(season_of(1, per), Season::Spring);
        assert_eq!(season_of(7, per), Season::Spring);
        assert_eq!(season_of(8, per), Season::Summer);
        assert_eq!(season_of(14, per), Season::Summer);
        assert_eq!(season_of(15, per), Season::Autumn);
        assert_eq!(season_of(21, per), Season::Autumn);
        assert_eq!(season_of(22, per), Season::Winter);
        assert_eq!(season_of(28, per), Season::Winter);
        assert_eq!(season_of(29, per), Season::Spring);
        assert_eq!(season_of(29 + 4 * 7, per), Season::Spring);
    }

    #[test]
    fn day_zero_and_negative_clamp_to_the_first_day() {
        assert_eq!(season_of(0, 7), Season::Spring);
        assert_eq!(season_of(-5, 7), Season::Spring);
        assert_eq!(year_day(0), 0);
        assert_eq!(year_day(3), 2);
    }

    #[test]
    fn season_fraction_runs_zero_to_one() {
        assert!((season_fraction(0.0, 7) - 0.0).abs() < 1e-6);
        assert!((season_fraction(3.5, 7) - 0.5).abs() < 1e-6);
        assert!((season_fraction(7.0, 7) - 0.0).abs() < 1e-6);
        assert!(season_fraction(f32::NAN, 7).is_finite());
    }

    #[test]
    fn keys_round_trip() {
        for season in Season::ALL {
            assert_eq!(Season::from_key(season.key()), Some(season));
        }
        assert_eq!(Season::from_key("monsoon"), None);
    }
}
