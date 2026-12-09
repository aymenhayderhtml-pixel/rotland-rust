//! Tuning for vehicle parts from `data/vehicle_parts.json` (V3).
//!
//! Every struct has a `Default` that mirrors the JSON file, and a test compares the two, so
//! the data file stays the source of truth while the code always has usable numbers.

use std::path::Path;
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::state::PartKind;

/// Engine wear: power loss, stalls and the items that fix it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineTuning {
    /// Item that fully replaces the engine.
    pub item: String,
    /// Cheaper item that only patches the engine.
    pub patch_item: String,
    /// Health one patch restores.
    pub patch_amount: f32,
    /// Below this the engine loses power.
    pub low_at: f32,
    /// Top speed and acceleration multiplier at engine health 0.
    pub min_speed_mul: f32,
    /// Below this the engine may stall.
    pub stall_below: f32,
    /// Chance per second of a stall.
    pub stall_chance_per_sec: f32,
}

impl Default for EngineTuning {
    fn default() -> Self {
        Self {
            item: "car_parts".into(),
            patch_item: "spark_plug".into(),
            patch_amount: 0.35,
            low_at: 0.35,
            min_speed_mul: 0.45,
            stall_below: 0.15,
            stall_chance_per_sec: 0.35,
        }
    }
}

/// Battery: a dead one means the engine will not start.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatteryTuning {
    pub item: String,
    pub dead_below: f32,
}

impl Default for BatteryTuning {
    fn default() -> Self {
        Self {
            item: "car_battery".into(),
            dead_below: 0.05,
        }
    }
}

/// Tires: flat ones lose grip.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TireTuning {
    pub item: String,
    pub flat_below: f32,
    pub min_grip_mul: f32,
}

impl Default for TireTuning {
    fn default() -> Self {
        Self {
            item: "tire".into(),
            flat_below: 0.15,
            min_grip_mul: 0.55,
        }
    }
}

/// Fuel tank: a damaged one leaks petrol.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FuelTankTuning {
    pub item: String,
    pub leak_below: f32,
    pub max_leak_litres_per_sec: f32,
}

impl Default for FuelTankTuning {
    fn default() -> Self {
        Self {
            item: "fuel_tank_part".into(),
            leak_below: 0.5,
            max_leak_litres_per_sec: 0.02,
        }
    }
}

/// Chassis: a bent one costs top speed.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChassisTuning {
    pub item: String,
    pub min_speed_mul: f32,
}

impl Default for ChassisTuning {
    fn default() -> Self {
        Self {
            item: "scrap_metal".into(),
            min_speed_mul: 0.6,
        }
    }
}

/// One item a wreck can give when salvaged.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SalvageDropDef {
    /// Part this drop comes from (`engine`, `battery`, ...).
    pub part: String,
    pub item: String,
    /// 0..1 roll below which this drop appears.
    pub chance: f32,
    pub min: u32,
    pub max: u32,
}

/// How long a salvage takes and what a wreck gives.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SalvageTuning {
    /// Seconds to strip a wreck with no Mechanics skill.
    pub base_seconds: f32,
    /// Share of the time taken off per Mechanics level.
    pub mechanics_speedup_per_level: f32,
    /// Most of the time the skill can take off (0..1).
    pub max_speedup: f32,
    /// A salvage never takes less than this.
    pub min_seconds: f32,
    pub drops: Vec<SalvageDropDef>,
}

impl Default for SalvageTuning {
    fn default() -> Self {
        Self {
            base_seconds: 6.0,
            mechanics_speedup_per_level: 0.04,
            max_speedup: 0.6,
            min_seconds: 1.5,
            drops: vec![
                SalvageDropDef {
                    part: "engine".into(),
                    item: "car_parts".into(),
                    chance: 0.45,
                    min: 1,
                    max: 1,
                },
                SalvageDropDef {
                    part: "engine".into(),
                    item: "spark_plug".into(),
                    chance: 0.35,
                    min: 1,
                    max: 1,
                },
                SalvageDropDef {
                    part: "battery".into(),
                    item: "car_battery".into(),
                    chance: 0.35,
                    min: 1,
                    max: 1,
                },
                SalvageDropDef {
                    part: "tires".into(),
                    item: "tire".into(),
                    chance: 0.55,
                    min: 1,
                    max: 2,
                },
                SalvageDropDef {
                    part: "fuel_tank".into(),
                    item: "fuel_tank_part".into(),
                    chance: 0.30,
                    min: 1,
                    max: 1,
                },
                SalvageDropDef {
                    part: "chassis".into(),
                    item: "scrap_metal".into(),
                    chance: 0.90,
                    min: 1,
                    max: 3,
                },
            ],
        }
    }
}

/// Everything in `data/vehicle_parts.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VehiclePartsConfig {
    pub engine: EngineTuning,
    pub battery: BatteryTuning,
    pub tires: TireTuning,
    pub fuel_tank: FuelTankTuning,
    pub chassis: ChassisTuning,
    pub salvage: SalvageTuning,
    /// How close the player must be to inspect a car's parts.
    pub inspect_reach_m: f32,
}

impl Default for VehiclePartsConfig {
    fn default() -> Self {
        Self {
            engine: EngineTuning::default(),
            battery: BatteryTuning::default(),
            tires: TireTuning::default(),
            fuel_tank: FuelTankTuning::default(),
            chassis: ChassisTuning::default(),
            salvage: SalvageTuning::default(),
            inspect_reach_m: 3.5,
        }
    }
}

impl VehiclePartsConfig {
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("vehicle_parts.json: {e}"))
    }

    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    pub fn from_repo() -> Result<Self, String> {
        Self::load(&paths::repo_path("data/vehicle_parts.json"))
    }

    /// The shared config, read from the repo once (defaults when the file is missing).
    pub fn shared() -> &'static Self {
        static CONFIG: OnceLock<VehiclePartsConfig> = OnceLock::new();
        CONFIG.get_or_init(|| Self::from_repo().unwrap_or_default())
    }

    /// The item that fully replaces one part.
    pub fn item(&self, kind: PartKind) -> &str {
        match kind {
            PartKind::Engine => &self.engine.item,
            PartKind::Battery => &self.battery.item,
            PartKind::Tires => &self.tires.item,
            PartKind::FuelTank => &self.fuel_tank.item,
            PartKind::Chassis => &self.chassis.item,
        }
    }

    /// The cheaper patch item of one part, when it has one.
    pub fn patch_item(&self, kind: PartKind) -> Option<&str> {
        match kind {
            PartKind::Engine if !self.engine.patch_item.is_empty() => Some(&self.engine.patch_item),
            _ => None,
        }
    }
}
