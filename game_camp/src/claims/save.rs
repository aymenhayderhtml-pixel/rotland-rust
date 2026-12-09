//! Save and load of the claim list under the "claims" key.

use serde_json::Value;

use super::state::Claims;

impl Claims {
    /// Writes the claim list as JSON (`{ "nextId": .., "claims": [..] }`).
    pub fn to_save(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// Restores the claim list, dropping broken entries and keeping at most `max_claims`.
    /// A damaged value starts an empty list.
    pub fn from_save(&mut self, value: &Value, max_claims: usize) {
        match serde_json::from_value::<Claims>(value.clone()) {
            Ok(mut saved) => {
                saved.sanitize(max_claims);
                *self = saved;
            }
            Err(_) => *self = Claims::new(),
        }
    }
}
