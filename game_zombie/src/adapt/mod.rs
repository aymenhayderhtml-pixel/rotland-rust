//! The Rot adapts (v3 Wave 4): per territory, the dead drift toward counters to how the player kills.
//! Skeleton by Claude 2026-12-15; W4-ADAPT fills the rules (numbers in data/rot_adapt.json).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Save key under systems.extra.
pub const ADAPT_SAVE_ID: &str = "rot_adapt";

/// How the player killed a zombie.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum KillMethod {
    Fire,
    Gun,
    Melee,
    Stealth,
    Explosive,
}

/// An adapted zombie kind layered on top of the base zombie.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Variant {
    /// Plain zombie, no change.
    Normal,
    /// Burn-resistant (answer to fire / explosives).
    Charred,
    /// Bullet-resistant (answer to guns).
    Armoured,
    /// Better senses (answer to stealth / melee sneaking).
    Keen,
}

/// Per-territory kill pressure (index = KillMethod as usize), slowly fading each day.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct AdaptState {
    #[serde(default)]
    pub pressure: BTreeMap<String, [f32; 5]>,
}

impl AdaptState {
    /// Counts one kill in `territory` ("" = wild / unknown).
    pub fn record_kill(&mut self, territory: &str, method: KillMethod) {
        self.pressure.entry(territory.to_string()).or_default()[method as usize] += 1.0;
    }

    /// Once per game day: pressure fades. Skeleton: no fade yet.
    pub fn day_passed(&mut self) {}

    /// Spawn weights for the variants in `territory`. Skeleton: always plain zombies.
    pub fn variant_weights(&self, _territory: &str) -> Vec<(Variant, f32)> {
        vec![(Variant::Normal, 1.0)]
    }

    /// Damage multiplier a variant takes from a kill method (1.0 = normal). Skeleton: always 1.
    pub fn damage_mult(_variant: Variant, _method: KillMethod) -> f32 {
        1.0
    }

    pub fn to_save(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// Old saves (no value) start empty.
    pub fn from_save(v: &Value) -> Self {
        serde_json::from_value(v.clone()).unwrap_or_default()
    }
}
