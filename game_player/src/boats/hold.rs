//! The motor boat's hold (R61-02): its size, read from `data/motor_boat.json`, and when it can be
//! opened. Pure logic. Rowing boats have no hold.

use serde_json::Value;

/// Size of the motor boat's hold, how far away it opens, and the hold-E time (R61-13).
#[derive(Clone, Debug, PartialEq)]
pub struct HoldConfig {
    pub slots: usize,
    pub max_weight: f32,
    /// Distance from the hull at which the hold opens on foot (`holdReachM`).
    pub reach_m: f32,
    /// How long E is held to open storage (`storageHoldSeconds`, shared with the saddlebags).
    pub hold_seconds: f32,
}

impl HoldConfig {
    /// Reads the hold keys from the text of `data/motor_boat.json`.
    pub fn from_motor_json(text: &str) -> Result<HoldConfig, String> {
        let value: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let number = |key: &str| {
            value
                .get(key)
                .and_then(Value::as_f64)
                .ok_or_else(|| format!("motor_boat.json is missing {key}"))
        };
        let slots = number("holdSlots")?;
        Ok(HoldConfig {
            slots: slots as usize,
            max_weight: number("holdMaxWeight")? as f32,
            reach_m: number("holdReachM")? as f32,
            hold_seconds: number("storageHoldSeconds")? as f32,
        })
    }
}

/// The hold opens when the player is close enough and is not riding (no opening while at the wheel).
pub fn can_open_hold(distance_m: f32, reach_m: f32, riding: bool) -> bool {
    !riding && distance_m <= reach_m
}

/// A hold without items (the boat hold is only for a repaired motor boat, so the caller checks that).
pub fn empty_hold_config() -> HoldConfig {
    HoldConfig {
        slots: 0,
        max_weight: 0.0,
        reach_m: 0.0,
        hold_seconds: f32::INFINITY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn storage_save_hold_reads_motor_json() {
        let text = std::fs::read_to_string(paths::repo_path("data/motor_boat.json"))
            .expect("data/motor_boat.json loads");
        let cfg = HoldConfig::from_motor_json(&text).expect("hold keys are there");
        assert_eq!(cfg.slots, 8);
        assert_eq!(cfg.max_weight, 60.0);
        assert_eq!(cfg.reach_m, 3.0);
        assert_eq!(cfg.hold_seconds, 0.6);
    }

    #[test]
    fn storage_fix_hold_reach_and_riding_rules() {
        assert!(can_open_hold(2.9, 3.0, false));
        assert!(!can_open_hold(3.1, 3.0, false), "too far from the hull");
        assert!(!can_open_hold(0.5, 3.0, true), "no opening at the wheel");
    }

    #[test]
    fn storage_save_hold_missing_keys_is_error() {
        assert!(HoldConfig::from_motor_json("{\"holdSlots\": 8}").is_err());
        assert!(HoldConfig::from_motor_json("{\"holdMaxWeight\": 60.0}").is_err());
        assert!(HoldConfig::from_motor_json("{\"holdSlots\": 8, \"holdMaxWeight\": 60.0, \"holdReachM\": 3.0}").is_err(), "no hold time");
        assert!(HoldConfig::from_motor_json("not json").is_err());
    }
}
