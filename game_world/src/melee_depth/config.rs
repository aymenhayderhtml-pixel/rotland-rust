//! Melee depth tuning from `data/melee_depth.json` (hit zones and charged swings).
//!
//! The numbers stay in data; this file only describes the shape and loads it.

use serde::Deserialize;
use std::sync::OnceLock;

/// Charged heavy swing ramp: hold attack past `minSeconds`, full power at `fullSeconds`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChargeConfig {
    pub min_seconds: f32,
    pub full_seconds: f32,
    pub max_damage_mult: f32,
    pub max_stagger_mult: f32,
    pub max_knockback_mult: f32,
    pub max_stamina_mult: f32,
    pub max_windup_mult: f32,
}

impl Default for ChargeConfig {
    fn default() -> Self {
        Self {
            min_seconds: 0.35,      // data: melee_depth.json charge.minSeconds
            full_seconds: 1.0,      // data: melee_depth.json charge.fullSeconds
            max_damage_mult: 1.8,   // data: melee_depth.json charge.maxDamageMult
            max_stagger_mult: 1.8,  // data: melee_depth.json charge.maxStaggerMult
            max_knockback_mult: 1.4, // data: melee_depth.json charge.maxKnockbackMult
            max_stamina_mult: 1.6,  // data: melee_depth.json charge.maxStaminaMult
            max_windup_mult: 1.15,  // data: melee_depth.json charge.maxWindupMult
        }
    }
}

/// Hit-zone heights and multipliers for melee hits.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeleeDepthConfig {
    pub version: u32,
    /// Standing body height, used to clamp an aim point onto a target.
    pub body_height_m: f32,
    /// Below this height a hit counts as a leg hit (cripples a zombie).
    pub hip_height_m: f32,
    /// At or above this height a hit counts as a head hit (crit).
    pub head_height_m: f32,
    pub head_damage_mult: f32,
    pub leg_damage_mult: f32,
    pub head_stagger_mult: f32,
    pub charge: ChargeConfig,
}

impl Default for MeleeDepthConfig {
    fn default() -> Self {
        Self {
            version: 1,             // data: melee_depth.json version
            body_height_m: 1.8,     // data: melee_depth.json bodyHeightM
            hip_height_m: 0.7,      // data: melee_depth.json hipHeightM
            head_height_m: 1.5,     // data: melee_depth.json headHeightM
            head_damage_mult: 1.5,  // data: melee_depth.json headDamageMult
            leg_damage_mult: 0.75,  // data: melee_depth.json legDamageMult
            head_stagger_mult: 1.2, // data: melee_depth.json headStaggerMult
            charge: ChargeConfig::default(),
        }
    }
}

impl MeleeDepthConfig {
    /// Parses the configuration from a JSON string.
    pub fn from_json(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| format!("invalid melee_depth.json: {e}"))
    }

    /// Loads `data/melee_depth.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/melee_depth.json");
        let raw = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&raw)
    }

    /// The shared configuration, loaded once. Falls back to the defaults if the file is missing.
    pub fn shared() -> &'static Self {
        static CFG: OnceLock<MeleeDepthConfig> = OnceLock::new();
        CFG.get_or_init(|| Self::from_repo().unwrap_or_default())
    }
}
