use serde_json::Value;

use super::state::MainQuestState;

/// Save key of the story progress in `systems.extra`.
pub const SAVE_ID: &str = "main_quest";

impl MainQuestState {
    /// Writes the progress as JSON (read notes, finished acts, the chosen ending).
    pub fn to_save(&self) -> Value {
        serde_json::to_value(self).unwrap_or_else(|_| Value::Object(Default::default()))
    }

    /// Restores the progress. A damaged value resets it to nothing read and returns Err.
    pub fn from_save(&mut self, value: &Value) -> Result<(), String> {
        match serde_json::from_value::<MainQuestState>(value.clone()) {
            Ok(state) => {
                *self = state;
                Ok(())
            }
            Err(e) => {
                *self = MainQuestState::new();
                Err(format!("could not read main quest save: {e}"))
            }
        }
    }
}
