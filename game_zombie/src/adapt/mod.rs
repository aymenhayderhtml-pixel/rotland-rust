//! The Rot adapts (v3 Wave 4): per territory, the dead drift toward counters to how the player kills.
//! Rules filled by W4-ADAPT; every number lives in `data/rot_adapt.json`.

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

/// Numbers for the adaptation rules (`data/rot_adapt.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AdaptConfig {
    /// Share of pressure lost each game day (0.1 = 10%).
    pub fade_per_day: f32,
    /// Total pressure a territory needs before variants can appear.
    pub min_total_pressure: f32,
    /// Minimum spawn share kept for plain Normal zombies.
    pub normal_floor: f32,
    /// Damage multiplier Charred zombies take from fire.
    pub charred_fire_mult: f32,
    /// Damage multiplier Charred zombies take from explosives.
    pub charred_explosive_mult: f32,
    /// Damage multiplier Armoured zombies take from guns.
    pub armoured_gun_mult: f32,
    /// Notice range multiplier for Keen zombies.
    pub keen_notice_mult: f32,
}

impl Default for AdaptConfig {
    fn default() -> Self {
        Self {
            fade_per_day: 0.1,
            min_total_pressure: 5.0,
            normal_floor: 0.15,
            charred_fire_mult: 0.4,
            charred_explosive_mult: 0.4,
            armoured_gun_mult: 0.5,
            keen_notice_mult: 1.6,
        }
    }
}

impl AdaptConfig {
    /// Parses the config text. Missing fields fall back to defaults.
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("rot_adapt.json: {e}"))
    }

    /// Loads `data/rot_adapt.json` through the repo path helper.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/rot_adapt.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }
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

    /// Once per game day: every territory's pressure fades by `fade_per_day`.
    pub fn day_passed(&mut self, cfg: &AdaptConfig) {
        let keep = (1.0 - cfg.fade_per_day).clamp(0.0, 1.0);
        for p in self.pressure.values_mut() {
            for v in p.iter_mut() {
                *v = (*v * keep).max(0.0);
            }
        }
        self.pressure.retain(|_, p| p.iter().any(|v| *v > 0.0));
    }

    /// Spawn weights for the variants in `territory` (always four entries, sums to 1).
    /// Below `min_total_pressure` only Normal has weight.
    pub fn variant_weights(&self, territory: &str, cfg: &AdaptConfig) -> Vec<(Variant, f32)> {
        let p = self.pressure.get(territory).copied().unwrap_or_default();
        let total: f32 = p.iter().sum();
        if total < cfg.min_total_pressure.max(f32::EPSILON) || total <= 0.0 {
            return vec![
                (Variant::Normal, 1.0),
                (Variant::Charred, 0.0),
                (Variant::Armoured, 0.0),
                (Variant::Keen, 0.0),
            ];
        }
        let floor = cfg.normal_floor.clamp(0.0, 1.0);
        let scale = (1.0 - floor) / total;
        vec![
            (Variant::Normal, floor),
            (Variant::Charred, (p[KillMethod::Fire as usize] + p[KillMethod::Explosive as usize]) * scale),
            (Variant::Armoured, p[KillMethod::Gun as usize] * scale),
            (Variant::Keen, (p[KillMethod::Melee as usize] + p[KillMethod::Stealth as usize]) * scale),
        ]
    }

    /// Damage multiplier a variant takes from a kill method (1.0 = normal).
    pub fn damage_mult(variant: Variant, method: KillMethod, cfg: &AdaptConfig) -> f32 {
        match (variant, method) {
            (Variant::Charred, KillMethod::Fire) => cfg.charred_fire_mult,
            (Variant::Charred, KillMethod::Explosive) => cfg.charred_explosive_mult,
            (Variant::Armoured, KillMethod::Gun) => cfg.armoured_gun_mult,
            _ => 1.0,
        }
    }

    /// Multiplier on how far a variant notices the player (1.0 = normal).
    pub fn notice_mult(variant: Variant, cfg: &AdaptConfig) -> f32 {
        match variant {
            Variant::Keen => cfg.keen_notice_mult,
            _ => 1.0,
        }
    }

    pub fn to_save(&self) -> Value {
        serde_json::to_value(self).unwrap_or(Value::Null)
    }

    /// Old saves (no value) start empty.
    pub fn from_save(v: &Value) -> Self {
        serde_json::from_value(v.clone()).unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
