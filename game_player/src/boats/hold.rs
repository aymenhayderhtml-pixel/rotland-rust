//! The motor boat's hold (R61-02): its size, read from `data/motor_boat.json`, and when it can be
//! opened. Pure logic. Rowing boats have no hold.

use serde_json::Value;

/// Size of the motor boat's hold.
#[derive(Clone, Debug, PartialEq)]
pub struct HoldConfig {
    pub slots: usize,
    pub max_weight: f32,
}

impl HoldConfig {
    /// Reads `holdSlots` and `holdMaxWeight` from the text of `data/motor_boat.json`.
    pub fn from_motor_json(text: &str) -> Result<HoldConfig, String> {
        let value: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        let slots = value
            .get("holdSlots")
            .and_then(Value::as_u64)
            .ok_or_else(|| "motor_boat.json is missing holdSlots".to_string())?;
        let max_weight = value
            .get("holdMaxWeight")
            .and_then(Value::as_f64)
            .ok_or_else(|| "motor_boat.json is missing holdMaxWeight".to_string())?;
        Ok(HoldConfig {
            slots: slots as usize,
            max_weight: max_weight as f32,
        })
    }
}

/// The hold opens when the player is close enough and is not riding (no opening while at the wheel).
pub fn can_open_hold(distance_m: f32, reach_m: f32, riding: bool) -> bool {
    !riding && distance_m <= reach_m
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
    }

    #[test]
    fn storage_save_hold_missing_keys_is_error() {
        assert!(HoldConfig::from_motor_json("{\"holdSlots\": 8}").is_err());
        assert!(HoldConfig::from_motor_json("{\"holdMaxWeight\": 60.0}").is_err());
        assert!(HoldConfig::from_motor_json("not json").is_err());
    }
}
