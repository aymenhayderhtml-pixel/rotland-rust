//! The tamed horse's hunger per frame (R52-07c): `fed` falls on foot and while ridden, and a
//! gallop drains it faster. The rules are in `game_world::horses::care` (`tick_fed`).

use game::horses::care::tick_fed;
use game::horses::ride::Gait;

use super::HorseSim;

impl HorseSim {
    /// Ticks the tamed horse's fed. `ridden` is true while the rider is on it, and a gallop
    /// then drains faster. Does nothing without a tamed horse.
    pub fn tick_care(&mut self, dt: f32, ridden: bool) {
        self.whistle_cooldown = (self.whistle_cooldown - dt).max(0.0);
        if self.tamed.is_none() {
            return;
        }
        let galloping = ridden && self.ride.gait == Gait::Gallop;
        tick_fed(&mut self.care, dt, galloping, &self.care_cfg);
    }
}
