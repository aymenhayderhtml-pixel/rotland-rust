//! Save data for world aging (V10 W7), stored under the key `world_aging`.

use serde::{Deserialize, Serialize};

/// The key this block is saved under.
pub const SAVE_KEY: &str = "world_aging";

/// The highest game day seen, so the world never looks younger after a reload.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorldAgingSave {
    #[serde(default)]
    pub highest_day: i32,
}

impl WorldAgingSave {
    /// Records `day` and returns the day the world ages by (never lower than before).
    pub fn observe(&mut self, day: i32) -> i32 {
        self.highest_day = self.highest_day.max(day);
        self.highest_day
    }
}

/// The journal line that shows the world age.
pub fn journal_line(day: i32) -> String {
    format!("World age: day {}", day.max(1))
}
