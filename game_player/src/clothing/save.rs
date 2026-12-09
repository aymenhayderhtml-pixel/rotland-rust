//! Saving and loading the worn clothing (`clothing` key in `systems.extra`).

use serde_json::{Map, Value};

use super::{slots::ClothingSlot, state::ClothingState};

impl ClothingState {
    /// `{ "worn": { "head": "cloth_cap" }, "wet": { "head": 0.4 } }`.
    pub fn to_save(&self) -> Value {
        let mut worn = Map::new();
        let mut wet = Map::new();
        for slot in ClothingSlot::ALL {
            if let Some(item_id) = self.worn(slot) {
                worn.insert(slot.id().to_string(), Value::String(item_id.to_string()));
                wet.insert(slot.id().to_string(), Value::from(self.wetness(slot)));
            }
        }
        let mut root = Map::new();
        root.insert("worn".into(), Value::Object(worn));
        root.insert("wet".into(), Value::Object(wet));
        Value::Object(root)
    }

    /// Restores the state. A missing or damaged value clears it (old saves have no key).
    pub fn from_save(&mut self, value: &Value) {
        *self = ClothingState::new();
        let Some(root) = value.as_object() else {
            return;
        };
        let worn = root.get("worn").and_then(Value::as_object);
        let wet = root.get("wet").and_then(Value::as_object);
        for slot in ClothingSlot::ALL {
            let item_id = worn
                .and_then(|map| map.get(slot.id()))
                .and_then(Value::as_str);
            if let Some(item_id) = item_id {
                self.equip(slot, item_id);
                let value = wet
                    .and_then(|map| map.get(slot.id()))
                    .and_then(Value::as_f64)
                    .unwrap_or(0.0) as f32;
                self.wet[slot.index()] = if value.is_finite() {
                    value.clamp(0.0, 1.0)
                } else {
                    0.0
                };
            }
        }
    }
}
