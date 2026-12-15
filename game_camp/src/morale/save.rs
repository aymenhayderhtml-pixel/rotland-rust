//! Save and load of the camp roster under the "camp_morale" key.

use serde_json::Value;

use super::config::MoraleConfig;
use super::state::CampMorale;

impl CampMorale {
    /// Writes `{ "members": [ .. ] }`.
    pub fn to_save(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// Restores the roster. Morale is clamped, unknown traits are dropped.
    /// A damaged value leaves the roster empty.
    pub fn from_save(&mut self, value: &Value, cfg: &MoraleConfig) {
        match serde_json::from_value::<CampMorale>(value.clone()) {
            Ok(mut saved) => {
                for m in &mut saved.members {
                    m.morale = m.morale.clamp(0.0, cfg.max);
                    m.traits.retain(|id| cfg.trait_def(id).is_some());
                }
                // Downed entries only make sense for members still on the roster.
                saved.downed.retain(|d| saved.members.iter().any(|m| m.id == d.id));
                *self = saved;
            }
            Err(_) => *self = CampMorale::default(),
        }
    }
}
