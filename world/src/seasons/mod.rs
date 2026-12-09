//! Seasons (V10 W1): a year is four seasons of seven game days (`data/seasons.json`).
//! The season of the clock's day drives the temperature, the weather, the snow cover and crops.

mod calendar;
mod config;
mod effects;
mod state;

pub use calendar::{Season, season_fraction, season_index, season_of, year_day};
pub use config::{SeasonDef, SeasonsData};
pub use effects::{adjust_weather, temperature_offset};
pub use state::{SAVE_ID, SeasonsState};
