//! Configuration for R81 far-zombie kinematic LOD (`data/far_zombies.json`).

use std::error::Error;
use std::path::Path;

use serde::Deserialize;

/// Distance thresholds, tick strides, and terrain-snap limits for cheap far zombies.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FarZombieConfig {
    #[serde(default, rename = "_why")]
    pub why: String,
    pub enter_distance_m: f32,
    pub exit_distance_m: f32,
    pub tier2_distance_m: f32,
    pub tier3_distance_m: f32,
    pub tier1_stride: u32,
    pub tier2_stride: u32,
    pub tier3_stride: u32,
    pub body_radius_m: f32,
    pub max_terrain_snap_delta_m: f32,
}

impl Default for FarZombieConfig {
    fn default() -> Self {
        Self {
            why: String::new(),
            enter_distance_m: 35.0,        // data: far_zombies.json enterDistanceM
            exit_distance_m: 28.0,         // data: far_zombies.json exitDistanceM
            tier2_distance_m: 60.0,        // data: far_zombies.json tier2DistanceM
            tier3_distance_m: 90.0,        // data: far_zombies.json tier3DistanceM
            tier1_stride: 2,               // data: far_zombies.json tier1Stride
            tier2_stride: 3,               // data: far_zombies.json tier2Stride
            tier3_stride: 4,               // data: far_zombies.json tier3Stride
            body_radius_m: 0.35,           // data: far_zombies.json bodyRadiusM
            max_terrain_snap_delta_m: 2.5, // data: far_zombies.json maxTerrainSnapDeltaM
        }
    }
}

impl FarZombieConfig {
    /// Parses `data/far_zombies.json` and validates hysteresis and stride monotonicity.
    pub fn from_json(text: &str) -> Result<Self, Box<dyn Error>> {
        let cfg: Self = serde_json::from_str(text)?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `FarZombieConfig` from a file path.
    pub fn load(path: &Path) -> Result<Self, Box<dyn Error>> {
        let text = std::fs::read_to_string(path)?;
        Self::from_json(&text)
    }

    /// Loads `data/far_zombies.json` via `paths::repo_path`.
    pub fn load_default() -> Result<Self, Box<dyn Error>> {
        Self::load(&paths::repo_path("data/far_zombies.json"))
    }

    /// Ensures hysteresis (`exit < enter`), ordered tiers, positive radii, and strides >= 1.
    pub fn validate(&self) -> Result<(), String> {
        if !(self.exit_distance_m > 0.0 && self.enter_distance_m > self.exit_distance_m) {
            return Err("far_zombies: enterDistanceM must exceed exitDistanceM > 0".into());
        }
        if !(self.tier2_distance_m >= self.enter_distance_m
            && self.tier3_distance_m >= self.tier2_distance_m)
        {
            return Err("far_zombies: tier distances must be non-decreasing from enterDistanceM".into());
        }
        if self.tier1_stride == 0 || self.tier2_stride < self.tier1_stride || self.tier3_stride < self.tier2_stride {
            return Err("far_zombies: tier strides must be >= 1 and non-decreasing".into());
        }
        if !(self.body_radius_m > 0.0 && self.max_terrain_snap_delta_m > 0.0) {
            return Err("far_zombies: bodyRadiusM and maxTerrainSnapDeltaM must be positive".into());
        }
        Ok(())
    }
}
