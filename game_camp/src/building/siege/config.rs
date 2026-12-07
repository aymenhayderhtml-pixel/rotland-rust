//! Siege configuration loaded from `data/siege.json`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

fn default_active_range() -> f32 {
    // data: siege.json activeRange
    60.0
}

fn default_reach() -> f32 {
    // data: siege.json reach
    1.6
}

fn default_hit_interval() -> f32 {
    // data: siege.json hitInterval
    1.2
}

fn default_door_multiplier() -> f32 {
    // data: siege.json doorMultiplier
    1.5
}

fn default_alert_seconds() -> f32 {
    // data: siege.json alertSeconds
    5.0
}

fn default_max_attackers() -> usize {
    // data: siege.json maxAttackers
    24
}

fn default_damage_value() -> f32 {
    // data: siege.json defaultDamage
    1.5
}

fn default_damage_map() -> HashMap<String, f32> {
    HashMap::from([
        ("walker".to_string(), 2.0),   // data: siege.json damage.walker
        ("runner".to_string(), 1.5),   // data: siege.json damage.runner
        ("crawler".to_string(), 1.0),  // data: siege.json damage.crawler
        ("screamer".to_string(), 0.8), // data: siege.json damage.screamer
        ("brute".to_string(), 18.0),   // data: siege.json damage.brute
    ])
}

/// Configuration for zombie attacks on player-built base parts, loaded from `data/siege.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SiegeConfig {
    #[serde(default = "default_active_range")]
    pub active_range: f32,
    #[serde(default = "default_reach")]
    pub reach: f32,
    #[serde(default = "default_hit_interval")]
    pub hit_interval: f32,
    #[serde(default = "default_door_multiplier")]
    pub door_multiplier: f32,
    #[serde(default = "default_alert_seconds")]
    pub alert_seconds: f32,
    #[serde(default = "default_max_attackers")]
    pub max_attackers: usize,
    #[serde(default = "default_damage_map")]
    pub damage: HashMap<String, f32>,
    #[serde(default = "default_damage_value")]
    pub default_damage: f32,
}

impl Default for SiegeConfig {
    fn default() -> Self {
        Self {
            active_range: default_active_range(),
            reach: default_reach(),
            hit_interval: default_hit_interval(),
            door_multiplier: default_door_multiplier(),
            alert_seconds: default_alert_seconds(),
            max_attackers: default_max_attackers(),
            damage: default_damage_map(),
            default_damage: default_damage_value(),
        }
    }
}

impl SiegeConfig {
    /// Parses a siege configuration from JSON text.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Loads `data/siege.json` from the repository root via `paths::repo_path`.
    pub fn from_repo() -> Result<Self, std::io::Error> {
        let path = paths::repo_path("data/siege.json");
        let text = std::fs::read_to_string(path)?;
        Self::from_json(&text)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
    }

    /// Returns the base hit damage for a zombie type, falling back to `default_damage`.
    pub fn damage_for(&self, kind: &str) -> f32 {
        self.damage
            .get(kind)
            .copied()
            .unwrap_or(self.default_damage)
            .max(0.0)
    }
}
