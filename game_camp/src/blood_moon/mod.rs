//! Blood Moon (V10-W3 Z2): every 7th night, a red sky from dusk and three waves at the camp.
//!
//! Pure rules and run state live here; `camp_nights` drives the waves through the existing
//! siege attack flow and `rotland` spawns them and tints the sky.

pub mod config;
pub mod rules;
pub mod runtime;

pub use config::{BloodHeatConfig, BloodMoonConfig, BloodRewardEntry};
pub use rules::{
    heat_zombies, is_blood_moon_night, is_blood_window, spawn_now, tint_color, tint_strength,
    wave_size, wave_specials,
};
pub use runtime::{
    BloodMoon, BloodMoonEvent, BloodMoonHud, BloodMoonInput, BloodMoonOut, BloodWavePlan,
};
