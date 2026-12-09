//! Save and load of the comfort state under the "comfort" key.

use serde_json::Value;

use super::state::{ComfortState, MAX_BUFF_SECONDS, MAX_REST_SECONDS};

impl ComfortState {
    /// Writes `{ "score": .., "restSeconds": .., "buffSeconds": .. }`.
    pub fn to_save(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// Restores the state. Missing fields stay at 0 and a damaged value resets it.
    pub fn from_save(&mut self, value: &Value) {
        match serde_json::from_value::<ComfortState>(value.clone()) {
            Ok(mut saved) => {
                saved.rest_seconds = saved.rest_seconds.clamp(0.0, MAX_REST_SECONDS);
                saved.buff_seconds = saved.buff_seconds.clamp(0.0, MAX_BUFF_SECONDS);
                *self = saved;
            }
            Err(_) => *self = ComfortState::default(),
        }
    }
}
