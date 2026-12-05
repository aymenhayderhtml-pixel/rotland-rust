use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::state::{DistressCall, DistressState};

/// Save shape: `{ "offers": [...], "accepted": [...] }`. Missing keys are empty.
#[derive(Serialize, Deserialize)]
struct DistressSave {
    #[serde(default)]
    offers: Vec<DistressCall>,
    #[serde(default)]
    accepted: Vec<DistressCall>,
}

impl DistressState {
    /// Writes the offers and accepted calls as JSON.
    pub fn to_save(&self) -> Value {
        let save = DistressSave {
            offers: self.offers().to_vec(),
            accepted: self.accepted().to_vec(),
        };
        serde_json::to_value(&save).unwrap_or_else(|_| Value::Object(Default::default()))
    }

    /// Restores offers and accepted calls. A damaged value resets the state to empty and returns Err.
    pub fn from_save(&mut self, value: &Value) -> Result<(), String> {
        match serde_json::from_value::<DistressSave>(value.clone()) {
            Ok(save) => {
                self.set_lists(save.offers, save.accepted);
                Ok(())
            }
            Err(e) => {
                self.set_lists(Vec::new(), Vec::new());
                Err(format!("could not read distress save: {e}"))
            }
        }
    }
}
