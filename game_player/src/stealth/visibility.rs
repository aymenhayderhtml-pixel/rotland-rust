//! Player visibility 0..1: 1 means a zombie notices the player at its full sight range,
//! 0 means almost invisible. Darkness, crouching, speed and the flashlight all shape it.

use super::config::StealthConfig;

/// What the visibility rule reads this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisibilityInput {
    /// Hour of the day, 0..24.
    pub hour: f32,
    /// True in the mine, a subway station or a tunnel: no daylight down there.
    pub underground: bool,
    pub crouching: bool,
    /// Horizontal speed in m/s.
    pub speed_mps: f32,
    /// The flashlight is on.
    pub flashlight: bool,
}

impl Default for VisibilityInput {
    fn default() -> Self {
        Self {
            hour: 12.0,
            underground: false,
            crouching: false,
            speed_mps: 0.0,
            flashlight: false,
        }
    }
}

/// 0 at night, 1 in full daylight (`world::daynight::day_factor`). Underground is always 0.
pub fn daylight(hour: f32, underground: bool) -> f32 {
    if underground {
        0.0
    } else {
        world::daynight::day_factor(hour)
    }
}

/// The notice-range multiplier for this frame, clamped to `min_visibility..=1`.
pub fn visibility(cfg: &StealthConfig, input: &VisibilityInput) -> f32 {
    let light = daylight(input.hour, input.underground);
    let mut v = cfg.night_light_mult + (cfg.day_light_mult - cfg.night_light_mult) * light;

    if input.crouching {
        v *= cfg.crouch_mult;
    }

    let span = (cfg.full_speed_mps - cfg.still_speed_mps).max(f32::EPSILON);
    let speed_frac = ((input.speed_mps - cfg.still_speed_mps) / span).clamp(0.0, 1.0);
    v *= cfg.still_speed_mult + (1.0 - cfg.still_speed_mult) * speed_frac;

    if input.flashlight {
        v = v.max(cfg.flashlight_min);
    }

    v.clamp(cfg.min_visibility, 1.0)
}
