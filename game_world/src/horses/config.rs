//! Horse configuration loaded from `data/horse.json`.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Gameplay, taming, scare, and follow parameters for horses (`data/horse.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct HorseConfig {
    pub food_items: Vec<String>,
    pub feeds_needed: u32,
    pub feed_range_m: f32,
    pub feed_trust_gain: f32,
    pub eat_seconds: f32,
    pub feed_cooldown_sec: f32,
    pub calm_trust_max: f32,
    pub calm_down_sec: f32,
    pub approach_range_m: f32,
    pub crouch_trust_per_sec: f32,
    pub walk_trust_per_sec: f32,
    pub sprint_threshold_mps: f32,
    pub scare_sprint_range_m: f32,
    pub loud_noise_min_radius_m: f32,
    pub scare_trust_loss: f32,
    pub shot_trust_loss: f32,
    pub rear_range_m: f32,
    pub rear_seconds: f32,
    pub flee_seconds: f32,
    pub walk_speed_mps: f32,
    pub trot_speed_mps: f32,
    pub gallop_speed_mps: f32,
    pub follow_distance_m: f32,
    pub stop_distance_m: f32,
    pub walk_start_distance_m: f32,
    pub trot_down_distance_m: f32,
    pub trot_up_distance_m: f32,
    pub gallop_down_distance_m: f32,
    pub gallop_up_distance_m: f32,
    pub catch_up_distance_m: f32,
    pub teleport_distance_m: f32,
    pub teleport_behind_m: f32,
    pub active_radius_m: f32,
    pub throttle_radius_m: f32,
    pub throttle_step_sec: f32,
    pub max_health: f32,
    pub hud_show_range_m: f32,
}

impl Default for HorseConfig {
    fn default() -> Self {
        Self {
            food_items: vec![
                "apple".to_string(),
                "carrot".to_string(),
                "wheat".to_string(),
            ],
            // data: horse.json feedsNeeded
            feeds_needed: 3,
            // data: horse.json feedRangeM
            feed_range_m: 2.5,
            // data: horse.json feedTrustGain
            feed_trust_gain: 25.0,
            // data: horse.json eatSeconds
            eat_seconds: 6.0,
            // data: horse.json feedCooldownSec
            feed_cooldown_sec: 14.0,
            // data: horse.json calmTrustMax
            calm_trust_max: 25.0,
            // data: horse.json calmDownSec
            calm_down_sec: 12.0,
            // data: horse.json approachRangeM
            approach_range_m: 12.0,
            // data: horse.json crouchTrustPerSec
            crouch_trust_per_sec: 0.5,
            // data: horse.json walkTrustPerSec
            walk_trust_per_sec: 0.35,
            // data: horse.json sprintThresholdMps
            sprint_threshold_mps: 4.8,
            // data: horse.json scareSprintRangeM
            scare_sprint_range_m: 16.0,
            // data: horse.json loudNoiseMinRadiusM
            loud_noise_min_radius_m: 12.0,
            // data: horse.json scareTrustLoss
            scare_trust_loss: 25.0,
            // data: horse.json shotTrustLoss
            shot_trust_loss: 45.0,
            // data: horse.json rearRangeM
            rear_range_m: 7.0,
            // data: horse.json rearSeconds
            rear_seconds: 0.9,
            // data: horse.json fleeSeconds
            flee_seconds: 6.0,
            // data: horse.json walkSpeedMps
            walk_speed_mps: 1.6,
            // data: horse.json trotSpeedMps
            trot_speed_mps: 4.0,
            // data: horse.json gallopSpeedMps
            gallop_speed_mps: 9.0,
            // data: horse.json followDistanceM
            follow_distance_m: 3.5,
            // data: horse.json stopDistanceM
            stop_distance_m: 1.2,
            // data: horse.json walkStartDistanceM
            walk_start_distance_m: 2.2,
            // data: horse.json trotDownDistanceM
            trot_down_distance_m: 2.4,
            // data: horse.json trotUpDistanceM
            trot_up_distance_m: 8.2,
            // data: horse.json gallopDownDistanceM
            gallop_down_distance_m: 9.0,
            // data: horse.json gallopUpDistanceM
            gallop_up_distance_m: 16.0,
            // data: horse.json catchUpDistanceM
            catch_up_distance_m: 10.0,
            // data: horse.json teleportDistanceM
            teleport_distance_m: 65.0,
            // data: horse.json teleportBehindM
            teleport_behind_m: 6.0,
            // data: horse.json activeRadiusM
            active_radius_m: 180.0,
            // data: horse.json throttleRadiusM
            throttle_radius_m: 90.0,
            // data: horse.json throttleStepSec
            throttle_step_sec: 0.25,
            // data: horse.json maxHealth
            max_health: 100.0,
            // data: horse.json hudShowRangeM
            hud_show_range_m: 15.0,
        }
    }
}

impl HorseConfig {
    /// Parses `HorseConfig` from JSON text and validates all ranges.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `HorseConfig` from a JSON file on disk.
    pub fn from_file(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("Could not open {}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Loads `HorseConfig` from the repository's `data/horse.json`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/horse.json");
        Self::from_file(&path)
    }

    /// Validates that all horse config fields are within valid gameplay ranges.
    pub fn validate(&self) -> Result<(), String> {
        let valid = !self.food_items.is_empty()
            && self.feeds_needed > 0
            && self.feed_range_m > 0.0
            && self.feed_trust_gain > 0.0
            && self.eat_seconds >= 0.0
            && self.feed_cooldown_sec >= 0.0
            && self.calm_trust_max >= 0.0
            && self.calm_down_sec >= 0.0
            && self.approach_range_m > 0.0
            && self.crouch_trust_per_sec >= 0.0
            && self.walk_trust_per_sec >= 0.0
            && self.sprint_threshold_mps > 0.0
            && self.scare_sprint_range_m > 0.0
            && self.loud_noise_min_radius_m > 0.0
            && self.scare_trust_loss >= 0.0
            && self.shot_trust_loss >= 0.0
            && self.rear_range_m >= 0.0
            && self.rear_seconds >= 0.0
            && self.flee_seconds >= 0.0
            && self.walk_speed_mps > 0.0
            && self.trot_speed_mps >= self.walk_speed_mps
            && self.gallop_speed_mps >= self.trot_speed_mps
            && self.follow_distance_m > 0.0
            && self.stop_distance_m > 0.0
            && self.walk_start_distance_m > self.stop_distance_m
            && self.trot_down_distance_m > self.stop_distance_m
            && self.trot_up_distance_m > self.trot_down_distance_m
            && self.gallop_down_distance_m > self.trot_down_distance_m
            && self.gallop_up_distance_m > self.gallop_down_distance_m
            && self.catch_up_distance_m >= self.follow_distance_m
            && self.teleport_distance_m > self.catch_up_distance_m
            && self.teleport_distance_m > self.gallop_up_distance_m
            && self.teleport_behind_m > 0.0
            && self.active_radius_m > 0.0
            && self.throttle_radius_m > 0.0
            && self.throttle_radius_m <= self.active_radius_m
            && self.throttle_step_sec > 0.0
            && self.max_health > 0.0
            && self.hud_show_range_m > 0.0;

        if !valid {
            return Err("data/horse.json has a value out of range".to_string());
        }
        Ok(())
    }
}
