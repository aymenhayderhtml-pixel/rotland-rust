//! Town reclaim state (V10 N6): kills counted per town, which towns are freed and when each
//! freed town last sent a supply drop. Saved under `reclaim`.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::config::ReclaimConfig;

/// Save key for the reclaim state.
pub const RECLAIM_SAVE_ID: &str = "reclaim";

/// One town's reclaim progress.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TownReclaim {
    pub kills: u32,
    pub reclaimed: bool,
    pub last_drop_day: i32,
}

/// Every town's reclaim progress, keyed by living-world town id.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ReclaimState {
    towns: BTreeMap<String, TownReclaim>,
}

impl ReclaimState {
    /// Zombies counted so far in `town`.
    pub fn kills(&self, town: &str) -> u32 {
        self.towns.get(town).map_or(0, |t| t.kills)
    }

    /// True once the town has been freed.
    pub fn is_reclaimed(&self, town: &str) -> bool {
        self.towns.get(town).is_some_and(|t| t.reclaimed)
    }

    /// Every freed town id, sorted (the outpost props and prompts read this).
    pub fn reclaimed_ids(&self) -> Vec<String> {
        self.towns
            .iter()
            .filter(|(_, t)| t.reclaimed)
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Adds kills to `town` and returns its new total.
    pub fn add_kills(&mut self, town: &str, count: u32) -> u32 {
        let entry = self.towns.entry(town.to_string()).or_default();
        entry.kills = entry.kills.saturating_add(count);
        entry.kills
    }

    /// True when a town that is not yet freed has enough kills and no plague nests left.
    pub fn ready(&self, town: &str, nests_left: usize, cfg: &ReclaimConfig) -> bool {
        !self.is_reclaimed(town) && self.kills(town) >= cfg.kills_needed && nests_left == 0
    }

    /// Frees `town` on `day`. Returns false when it was already freed.
    pub fn liberate(&mut self, town: &str, day: i32) -> bool {
        let entry = self.towns.entry(town.to_string()).or_default();
        if entry.reclaimed {
            return false;
        }
        entry.reclaimed = true;
        entry.last_drop_day = day;
        true
    }

    /// Freed towns whose supply drop is due on `day`. Each returned town's drop clock restarts.
    pub fn due_drops(&mut self, day: i32, cfg: &ReclaimConfig) -> Vec<String> {
        let mut due = Vec::new();
        for (id, town) in self.towns.iter_mut() {
            if town.reclaimed && day - town.last_drop_day >= cfg.drop_every_days {
                town.last_drop_day = day;
                due.push(id.clone());
            }
        }
        due
    }

    /// The save value stored under `reclaim`.
    pub fn to_save(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }

    /// Restores the saved state. A bad value keeps the current state.
    pub fn load_save(&mut self, value: &serde_json::Value) {
        if let Ok(state) = serde_json::from_value::<Self>(value.clone()) {
            *self = state;
        }
    }
}
