//! Storm fronts (R88): weather moves as fronts over the days instead of random spells. The pure
//! schedule is in `schedule.rs`; the numbers are in `data/weather_fronts.json`.

mod config;
mod schedule;
#[cfg(test)]
mod tests;

pub use config::{FrontConfig, FrontKind, FrontWeight};
pub use schedule::{envelope, sample, smooth01, unit_hash, weather_for, FrontSample};
