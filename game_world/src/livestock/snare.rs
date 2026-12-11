//! Wire snares: placed by a bush, each game hour may catch one animal. Pure rules.

use serde::{Deserialize, Serialize};

use super::config::SnareConfig;
use super::rng::LivestockRng;

/// Chance that a snare catches something during `hours` of game time.
pub fn catch_chance(cfg: &SnareConfig, hours: f32) -> f32 {
    if !hours.is_finite() || hours <= 0.0 {
        return 0.0;
    }
    let p = cfg.catch_chance_per_hour.clamp(0.0, 1.0);
    1.0 - (1.0 - p).powf(hours)
}

/// True when a snare may be placed this far from the nearest bush.
pub fn can_place_near_bush(cfg: &SnareConfig, distance_to_bush_m: f32) -> bool {
    distance_to_bush_m.is_finite()
        && distance_to_bush_m >= 0.0
        && distance_to_bush_m <= cfg.max_bush_distance_m
}

/// One placed snare. `set` means it is on the ground, `caught` means it holds an animal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Snare {
    pub set: bool,
    pub caught: bool,
}

impl Snare {
    /// Sets the snare. Returns false if one is already on the ground.
    pub fn place(&mut self) -> bool {
        if self.set {
            return false;
        }
        *self = Self { set: true, caught: false };
        true
    }

    /// Runs `hours` of game time. Returns true on the step that catches an animal.
    pub fn advance(&mut self, cfg: &SnareConfig, hours: f32, rng: &mut LivestockRng) -> bool {
        if !self.set || self.caught {
            return false;
        }
        if rng.next_unit() < catch_chance(cfg, hours) {
            self.caught = true;
            return true;
        }
        false
    }

    /// Takes the animal out of a caught snare. The snare is then gone. Returns true if
    /// something was taken.
    pub fn collect(&mut self) -> bool {
        if !self.caught {
            return false;
        }
        *self = Self::default();
        true
    }
}
