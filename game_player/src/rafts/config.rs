//! Raft, skiff and dock tuning, loaded from `data/rafts.json`.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Tuning for one floating vehicle (the cargo raft or the skiff).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RaftTuning {
    pub top_speed_mps: f32,
    pub accel_mps2: f32,
    pub brake_mps2: f32,
    pub reverse_speed_mps: f32,
    pub turn_rate_deg_per_sec: f32,
    pub hull_half_width_m: f32,
    pub hull_half_length_m: f32,
    pub hold_slots: usize,
    pub hold_max_weight: f32,
    pub get_in_range_m: f32,
    pub craft_scrap: u32,
    pub craft_planks: u32,
    /// How far the hull rises and falls on the water.
    pub bob_amplitude_m: f32,
    /// Bobs per second of the up-and-down motion.
    pub bob_speed: f32,
    /// Height of the deck above the water line (where the rider stands).
    pub deck_height_m: f32,
}

impl Default for RaftTuning {
    fn default() -> Self {
        Self {
            // data: rafts.json cargo.topSpeedMps (skiff is faster)
            top_speed_mps: 1.2,
            accel_mps2: 0.4,
            brake_mps2: 0.6,
            reverse_speed_mps: 0.5,
            turn_rate_deg_per_sec: 15.0,
            hull_half_width_m: 1.5,
            hull_half_length_m: 2.2,
            hold_slots: 24,
            hold_max_weight: 300.0,
            get_in_range_m: 2.5,
            craft_scrap: 12,
            craft_planks: 8,
            // data: rafts.json cargo.bobAmplitudeM
            bob_amplitude_m: 0.06,
            bob_speed: 1.6,
            deck_height_m: 0.15,
        }
    }
}

/// Dock size and how close a raft must be to count as parked.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct DockTuning {
    pub half_width_m: f32,
    pub half_length_m: f32,
    pub park_reach_m: f32,
    pub craft_planks: u32,
    pub craft_scrap: u32,
}

impl Default for DockTuning {
    fn default() -> Self {
        Self {
            half_width_m: 1.0,
            half_length_m: 2.2,
            park_reach_m: 3.0,
            craft_planks: 6,
            craft_scrap: 2,
        }
    }
}

/// All raft tuning: the cargo raft, the skiff and the dock.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RaftsConfig {
    pub cargo: RaftTuning,
    pub skiff: RaftTuning,
    pub dock: DockTuning,
}

impl RaftsConfig {
    /// Reads the raft tuning from the text of `data/rafts.json`. Unknown keys (like `_why`) are ignored.
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| e.to_string())
    }

    /// Reads `data/rafts.json` from the repo.
    pub fn from_repo() -> Result<Self, Box<dyn std::error::Error>> {
        Self::load(&paths::repo_path("data/rafts.json"))
    }

    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let text = std::fs::read_to_string(path)?;
        Ok(Self::from_json(&text)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skiff_is_faster_and_smaller_than_cargo() {
        let text = include_str!("../../../data/rafts.json");
        let cfg = RaftsConfig::from_json(text).expect("parses");
        assert!(cfg.skiff.top_speed_mps > cfg.cargo.top_speed_mps);
        assert!(cfg.skiff.hold_slots < cfg.cargo.hold_slots);
    }

    #[test]
    fn json_reads_camel_case_and_ignores_why() {
        let text = r#"{"cargo":{"topSpeedMps":2.0,"holdSlots":10},"_why":{"cargo":"x"}}"#;
        let cfg = RaftsConfig::from_json(text).expect("parses");
        assert_eq!(cfg.cargo.top_speed_mps, 2.0);
        assert_eq!(cfg.cargo.hold_slots, 10);
        assert_eq!(cfg.skiff, RaftTuning::default());
    }
}
