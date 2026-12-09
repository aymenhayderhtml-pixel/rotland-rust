//! Numbers of the order wheel and the dog training (`data/orders.json`).

use std::path::Path;

use serde::Deserialize;

/// One order-wheel and dog-training setup from `data/orders.json`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrdersConfig {
    /// Seconds the key must be held before the wheel opens.
    pub wheel_hold_seconds: f32,
    /// How far from the player an order can pick a zombie target.
    pub attack_range_m: f32,
    /// How far from the player companions and the dog look for loot.
    pub loot_radius_m: f32,
    /// How close a companion must be to the player to finish "Retreat to me".
    pub retreat_distance_m: f32,
    /// How far ahead of the player "Scout ahead" sends a follower.
    pub scout_ahead_m: f32,
    /// Seconds a "Scout ahead" order lasts before the follower comes back.
    pub scout_seconds: f32,
    /// Seconds a "Loot nearby" order lasts before the follower comes back.
    pub loot_seconds: f32,
    /// Dog level that unlocks a specialty.
    pub dog_specialty_level: u32,
    /// Dog XP gained for one bite.
    pub dog_xp_per_bite: u32,
    /// Dog XP needed for one level.
    pub dog_xp_per_level: u32,
    /// Tracker: radius of the zombie marks on the compass.
    pub dog_tracker_radius_m: f32,
    /// Guard: extra bite reach.
    pub dog_guard_range_bonus_m: f32,
    /// Guard: bite cooldown multiplier (below 1 bites faster).
    pub dog_guard_cooldown_factor: f32,
    /// Packhound: extra pack weight in kg.
    pub dog_pack_weight_bonus: f32,
}

impl Default for OrdersConfig {
    fn default() -> Self {
        Self {
            wheel_hold_seconds: 0.25,      // data: orders.json wheelHoldSeconds
            attack_range_m: 30.0,         // data: orders.json attackRangeM
            loot_radius_m: 15.0,          // data: orders.json lootRadiusM
            retreat_distance_m: 4.0,      // data: orders.json retreatDistanceM
            scout_ahead_m: 25.0,          // data: orders.json scoutAheadM
            scout_seconds: 30.0,          // data: orders.json scoutSeconds
            loot_seconds: 20.0,           // data: orders.json lootSeconds
            dog_specialty_level: 5,       // data: orders.json dogSpecialtyLevel
            dog_xp_per_bite: 2,           // data: orders.json dogXpPerBite
            dog_xp_per_level: 8,          // data: orders.json dogXpPerLevel
            dog_tracker_radius_m: 40.0,   // data: orders.json dogTrackerRadiusM
            dog_guard_range_bonus_m: 0.6, // data: orders.json dogGuardRangeBonusM
            dog_guard_cooldown_factor: 0.6, // data: orders.json dogGuardCooldownFactor
            dog_pack_weight_bonus: 6.0,   // data: orders.json dogPackWeightBonus
        }
    }
}

impl OrdersConfig {
    /// Loads `data/orders.json` from the repository path.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/orders.json");
        Self::from_path(&path)
    }

    /// Loads `OrdersConfig` from a JSON file at `path`.
    pub fn from_path(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses `OrdersConfig` from a JSON string and checks the numbers.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let cfg: Self =
            serde_json::from_str(json).map_err(|e| format!("invalid orders.json: {e}"))?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Checks that every number is in a playable range.
    pub fn validate(&self) -> Result<(), String> {
        if !(0.0..=2.0).contains(&self.wheel_hold_seconds) {
            return Err("wheelHoldSeconds must be 0..2".to_string());
        }
        if self.attack_range_m <= 0.0 || self.loot_radius_m <= 0.0 || self.scout_ahead_m <= 0.0 {
            return Err("ranges must be positive".to_string());
        }
        if self.retreat_distance_m < 0.0
            || self.scout_seconds < 0.0
            || self.loot_seconds < 0.0
        {
            return Err("timers must not be negative".to_string());
        }
        if self.dog_specialty_level == 0 || self.dog_xp_per_level == 0 {
            return Err("dog level numbers must be positive".to_string());
        }
        if self.dog_tracker_radius_m <= 0.0
            || self.dog_guard_range_bonus_m < 0.0
            || !(0.1..=1.0).contains(&self.dog_guard_cooldown_factor)
            || self.dog_pack_weight_bonus < 0.0
        {
            return Err("dog specialty numbers out of range".to_string());
        }
        Ok(())
    }
}
