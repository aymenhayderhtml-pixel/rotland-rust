//! The mystery of the Rot (v3 Wave 6): fragments (notes, symbols, strange places) the player finds.
//! Story stays unexplained on purpose (owner 2026-12-15). Skeleton by Claude; W6-CLUES fills it.

use std::collections::BTreeSet;

mod config;
#[cfg(test)]
mod tests;

pub use config::{Fragment, FragmentKind, MysteryConfig};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Save key under systems.extra.
pub const MYSTERY_SAVE_ID: &str = "mystery";

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MysteryState {
    /// Fragment ids found (ids from data/mystery.json).
    #[serde(default)]
    pub found: BTreeSet<String>,
    /// True once the player has stood in the heart of the Hollow.
    #[serde(default)]
    pub reached_heart: bool,
}

impl MysteryState {
    /// Marks a fragment found; true if it is new.
    pub fn find(&mut self, id: &str) -> bool {
        self.found.insert(id.to_string())
    }

    pub fn count(&self) -> usize {
        self.found.len()
    }

    pub fn to_save(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// Old saves (no value) start empty.
    pub fn from_save(v: &Value) -> Self {
        serde_json::from_value(v.clone()).unwrap_or_default()
    }
}
