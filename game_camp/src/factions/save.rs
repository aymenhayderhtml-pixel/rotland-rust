//! Save and load of the faction standings under the "factions" key.

use serde_json::Value;

use super::config::FactionsConfig;
use super::state::FactionState;

impl FactionState {
    /// Writes the standings as `{ "rep": { "<faction>": <rep>, ... } }`.
    pub fn to_save(&self) -> Value {
        serde_json::to_value(self).unwrap_or_else(|_| Value::Object(Default::default()))
    }

    /// Restores the standings, clamping them and adding factions a save does not have.
    /// A damaged value resets to the starting standings and returns Err.
    pub fn from_save(&mut self, value: &Value, config: &FactionsConfig) -> Result<(), String> {
        match serde_json::from_value::<FactionState>(value.clone()) {
            Ok(saved) => {
                *self = FactionState::new(config);
                for (id, rep) in saved.entries() {
                    self.set_rep(id, rep, config);
                }
                self.ensure(config);
                Ok(())
            }
            Err(e) => {
                *self = FactionState::new(config);
                Err(format!("could not read faction save: {e}"))
            }
        }
    }
}
