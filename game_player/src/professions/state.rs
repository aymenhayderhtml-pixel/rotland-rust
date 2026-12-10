//! The saved profession choice (save key `profession`).

use serde::{Deserialize, Serialize};

use super::setup::NewGameSetup;

/// The save key in `systems.extra`.
pub const SAVE_ID: &str = "profession";

/// The profession, traits and sandbox options of this world. Saved so the
/// choice can be shown again and read back after a load.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfessionState {
    #[serde(default)]
    pub setup: NewGameSetup,
}

impl ProfessionState {
    /// An empty choice (old saves and worlds started before the setup screen).
    pub fn new() -> Self {
        Self::default()
    }

    /// The choice made on the new game screen.
    pub fn from_setup(setup: NewGameSetup) -> Self {
        Self { setup }
    }

    /// The saved choice, if there is one.
    pub fn setup(&self) -> Option<&NewGameSetup> {
        if self.setup.profession.is_empty() {
            None
        } else {
            Some(&self.setup)
        }
    }

    /// Save value for the `profession` key.
    pub fn to_save(&self) -> serde_json::Value {
        serde_json::to_value(self).unwrap_or(serde_json::Value::Null)
    }

    /// Reads a saved value; broken data keeps the current choice.
    pub fn from_save(&mut self, value: &serde_json::Value) {
        if let Ok(state) = serde_json::from_value::<ProfessionState>(value.clone()) {
            *self = state;
        }
    }
}
