//! Smart companion AI tuning loaded from `data/companion_ai.json`.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::guild::recruits::RecruitRole;

/// Utility scoring weights for the six companion tactical intentions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UtilityWeights {
    pub protect: f32,
    pub retreat: f32,
    pub heal: f32,
    pub reload: f32,
    pub cover: f32,
    pub combat: f32,
}

impl Default for UtilityWeights {
    fn default() -> Self {
        Self {
            protect: 0.88, // data: companion_ai.json utilityWeights.protect
            retreat: 0.95, // data: companion_ai.json utilityWeights.retreat
            heal: 0.80,    // data: companion_ai.json utilityWeights.heal
            reload: 0.78,  // data: companion_ai.json utilityWeights.reload
            cover: 0.62,   // data: companion_ai.json utilityWeights.cover
            combat: 0.45,  // data: companion_ai.json utilityWeights.combat
        }
    }
}

/// Per-role multipliers applied to utility scores.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RoleMultipliers {
    pub fighter: UtilityWeights,
    pub guard: UtilityWeights,
    pub scavenger: UtilityWeights,
}

impl Default for RoleMultipliers {
    fn default() -> Self {
        Self {
            fighter: UtilityWeights {
                protect: 1.0,  // data: companion_ai.json roleMultipliers.fighter.protect
                retreat: 0.85, // data: companion_ai.json roleMultipliers.fighter.retreat
                heal: 0.9,     // data: companion_ai.json roleMultipliers.fighter.heal
                reload: 1.0,   // data: companion_ai.json roleMultipliers.fighter.reload
                cover: 0.9,    // data: companion_ai.json roleMultipliers.fighter.cover
                combat: 1.15,  // data: companion_ai.json roleMultipliers.fighter.combat
            },
            guard: UtilityWeights {
                protect: 1.25, // data: companion_ai.json roleMultipliers.guard.protect
                retreat: 0.75, // data: companion_ai.json roleMultipliers.guard.retreat
                heal: 0.95,    // data: companion_ai.json roleMultipliers.guard.heal
                reload: 1.0,   // data: companion_ai.json roleMultipliers.guard.reload
                cover: 1.05,   // data: companion_ai.json roleMultipliers.guard.cover
                combat: 1.0,   // data: companion_ai.json roleMultipliers.guard.combat
            },
            scavenger: UtilityWeights {
                protect: 0.7,  // data: companion_ai.json roleMultipliers.scavenger.protect
                retreat: 1.25, // data: companion_ai.json roleMultipliers.scavenger.retreat
                heal: 1.1,     // data: companion_ai.json roleMultipliers.scavenger.heal
                reload: 1.0,   // data: companion_ai.json roleMultipliers.scavenger.reload
                cover: 1.15,   // data: companion_ai.json roleMultipliers.scavenger.cover
                combat: 0.75,  // data: companion_ai.json roleMultipliers.scavenger.combat
            },
        }
    }
}

impl RoleMultipliers {
    /// Returns the multiplier set for `role`.
    pub fn for_role(&self, role: RecruitRole) -> &UtilityWeights {
        match role {
            RecruitRole::Fighter => &self.fighter,
            RecruitRole::Guard => &self.guard,
            RecruitRole::Scavenger => &self.scavenger,
        }
    }
}

/// Smart companion AI and ammo/heal/cover tuning loaded from `data/companion_ai.json`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CompanionAiConfig {
    pub mag_size: u32,
    pub initial_reserve_ammo: u32,
    pub low_ammo_fraction: f32,
    pub ranged_range_m: f32,
    pub ranged_cooldown_s: f32,
    pub ranged_damage_multiplier: f32,
    pub reload_duration_s: f32,
    pub initial_medkits: u32,
    pub heal_duration_s: f32,
    pub heal_amount_fraction: f32,
    pub heal_threshold_fraction: f32,
    pub heal_safe_distance_m: f32,
    pub retreat_threshold_fraction: f32,
    pub retreat_danger_radius_m: f32,
    pub protect_player_radius_m: f32,
    pub protect_player_low_hp_fraction: f32,
    pub cover_search_radius_m: f32,
    pub cover_safe_offset_m: f32,
    pub hysteresis_bonus: f32,
    pub bubble_duration_s: f32,
    pub bubble_fade_s: f32,
    pub speaker_cooldown_s: f32,
    pub global_cooldown_s: f32,
    pub utility_weights: UtilityWeights,
    pub role_multipliers: RoleMultipliers,
}

impl Default for CompanionAiConfig {
    fn default() -> Self {
        Self {
            mag_size: 12,                       // data: companion_ai.json magSize
            initial_reserve_ammo: 48,           // data: companion_ai.json initialReserveAmmo
            low_ammo_fraction: 0.25,            // data: companion_ai.json lowAmmoFraction
            ranged_range_m: 11.0,               // data: companion_ai.json rangedRangeM
            ranged_cooldown_s: 0.9,             // data: companion_ai.json rangedCooldownS
            ranged_damage_multiplier: 0.85,     // data: companion_ai.json rangedDamageMultiplier
            reload_duration_s: 1.6,             // data: companion_ai.json reloadDurationS
            initial_medkits: 2,                 // data: companion_ai.json initialMedkits
            heal_duration_s: 2.2,               // data: companion_ai.json healDurationS
            heal_amount_fraction: 0.35,         // data: companion_ai.json healAmountFraction
            heal_threshold_fraction: 0.55,      // data: companion_ai.json healThresholdFraction
            heal_safe_distance_m: 4.0,          // data: companion_ai.json healSafeDistanceM
            retreat_threshold_fraction: 0.28,   // data: companion_ai.json retreatThresholdFraction
            retreat_danger_radius_m: 5.5,       // data: companion_ai.json retreatDangerRadiusM
            protect_player_radius_m: 6.0,       // data: companion_ai.json protectPlayerRadiusM
            protect_player_low_hp_fraction: 0.45, // data: companion_ai.json protectPlayerLowHpFraction
            cover_search_radius_m: 10.0,        // data: companion_ai.json coverSearchRadiusM
            cover_safe_offset_m: 1.4,           // data: companion_ai.json coverSafeOffsetM
            hysteresis_bonus: 0.12,             // data: companion_ai.json hysteresisBonus
            bubble_duration_s: 3.2,             // data: companion_ai.json bubbleDurationS
            bubble_fade_s: 0.6,                 // data: companion_ai.json bubbleFadeS
            speaker_cooldown_s: 6.0,            // data: companion_ai.json speakerCooldownS
            global_cooldown_s: 2.5,             // data: companion_ai.json globalCooldownS
            utility_weights: UtilityWeights::default(),
            role_multipliers: RoleMultipliers::default(),
        }
    }
}

impl CompanionAiConfig {
    /// Loads `data/companion_ai.json` from `path`.
    pub fn load_from_file(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        serde_json::from_str(&raw)
            .map_err(|e| format!("failed to parse {}: {e}", path.display()))
    }

    /// Loads `data/companion_ai.json` via `paths::repo_path`.
    pub fn from_repo() -> Result<Self, String> {
        Self::load_from_file(&paths::repo_path("data/companion_ai.json"))
    }
}
