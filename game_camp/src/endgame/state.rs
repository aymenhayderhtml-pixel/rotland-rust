//! Endings reached in this run. Saved under the "endgame" save key.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::config::EndgameConfig;
use super::progress::{reached_endings, EndgameProgress};

/// Save key of the endings in `systems.extra`.
pub const SAVE_ID: &str = "endgame";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct EndgameState {
    reached: BTreeSet<String>,
}

impl EndgameState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_reached(&self, ending_id: &str) -> bool {
        self.reached.contains(ending_id)
    }

    /// Sorted ids of the endings reached so far.
    pub fn reached_list(&self) -> Vec<String> {
        self.reached.iter().cloned().collect()
    }

    /// Marks every ending met by `progress`. Returns only the ids that are new this time,
    /// so each ending screen shows once.
    pub fn update(&mut self, cfg: &EndgameConfig, progress: &EndgameProgress) -> Vec<String> {
        reached_endings(cfg, progress)
            .into_iter()
            .filter(|id| self.reached.insert(id.clone()))
            .collect()
    }

    pub fn to_save(&self) -> Value {
        serde_json::to_value(self).unwrap_or_else(|_| Value::Object(Default::default()))
    }

    /// Restores the endings. A damaged value resets them to none and returns Err.
    pub fn from_save(&mut self, value: &Value) -> Result<(), String> {
        match serde_json::from_value::<EndgameState>(value.clone()) {
            Ok(state) => {
                *self = state;
                Ok(())
            }
            Err(e) => {
                *self = EndgameState::new();
                Err(format!("could not read endgame save: {e}"))
            }
        }
    }
}
