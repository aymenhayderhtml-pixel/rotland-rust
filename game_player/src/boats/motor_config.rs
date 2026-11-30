//! Motor boat tuning, loaded from `data/motor_boat.json`. The hull size is read from `data/boats.json`
//! (`hull`), never copied here.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::config::BoatConfig;

/// One repair item and the health it restores.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RepairItem {
    pub item: String,
    pub health: f32,
}

/// Configuration for the motor boat.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MotorConfig {
    pub top_speed_mps: f32,
    pub accel_mps2: f32,
    pub brake_mps2: f32,
    pub coast_decel_mps2: f32,
    pub reverse_speed_mps: f32,
    pub turn_rate_slow_deg_per_sec: f32,
    pub turn_rate_fast_deg_per_sec: f32,
    pub paddle_speed_mps: f32,
    pub tank_litres: f32,
    pub start_fuel_litres: f32,
    pub fuel_can_litres: f32,
    pub litres_per_metre: f32,
    pub idle_litres_per_sec: f32,
    pub max_health: f32,
    pub start_repair_health: f32,
    pub zombie_damage_per_sec: f32,
    pub bump_speed_mps: f32,
    pub bump_damage: f32,
    pub repair_start: BTreeMap<String, u32>,
    pub repair_items: Vec<RepairItem>,
    pub noise_radius_idle_m: f32,
    pub noise_radius_full_m: f32,
    pub noise_interval_sec: f32,
    pub found_radius_m: f32,
    /// The model's origin is this far below the water line (its bottom), so it is drawn lower.
    pub model_origin_below_waterline_m: f32,
    /// The driver's seat point: right, up from the water line, forward (bow is +forward).
    pub seat_offset_m: [f32; 3],
    pub chase_cam_distance_m: f32,
    pub chase_cam_height_m: f32,
    /// Rowing boat hull (width, length, shallow limit), from `data/boats.json`. Not in the JSON file.
    #[serde(skip)]
    pub hull: BoatConfig,
}

impl Default for MotorConfig {
    fn default() -> Self {
        let mut repair_start = BTreeMap::new();
        // data: motor_boat.json repairStart
        repair_start.insert("scrap_metal".to_string(), 4);
        // data: motor_boat.json repairStart
        repair_start.insert("car_parts".to_string(), 1);
        // data: motor_boat.json repairStart
        repair_start.insert("battery".to_string(), 1);
        Self {
            // data: motor_boat.json topSpeedMps
            top_speed_mps: 7.5,
            // data: motor_boat.json accelMps2
            accel_mps2: 2.0,
            // data: motor_boat.json brakeMps2
            brake_mps2: 3.0,
            // data: motor_boat.json coastDecelMps2
            coast_decel_mps2: 0.4,
            // data: motor_boat.json reverseSpeedMps
            reverse_speed_mps: 2.0,
            // data: motor_boat.json turnRateSlowDegPerSec
            turn_rate_slow_deg_per_sec: 60.0,
            // data: motor_boat.json turnRateFastDegPerSec
            turn_rate_fast_deg_per_sec: 20.0,
            // data: motor_boat.json paddleSpeedMps
            paddle_speed_mps: 0.8,
            // data: motor_boat.json tankLitres
            tank_litres: 20.0,
            // data: motor_boat.json startFuelLitres
            start_fuel_litres: 0.0,
            // data: motor_boat.json fuelCanLitres
            fuel_can_litres: 10.0,
            // data: motor_boat.json litresPerMetre
            litres_per_metre: 0.01,
            // data: motor_boat.json idleLitresPerSec
            idle_litres_per_sec: 0.005,
            // data: motor_boat.json maxHealth
            max_health: 100.0,
            // data: motor_boat.json startRepairHealth
            start_repair_health: 60.0,
            // data: motor_boat.json zombieDamagePerSec
            zombie_damage_per_sec: 6.0,
            // data: motor_boat.json bumpSpeedMps
            bump_speed_mps: 4.0,
            // data: motor_boat.json bumpDamage
            bump_damage: 5.0,
            repair_start,
            repair_items: vec![
                // data: motor_boat.json repairItems
                RepairItem {
                    item: "scrap_metal".to_string(),
                    health: 25.0,
                },
                // data: motor_boat.json repairItems
                RepairItem {
                    item: "car_parts".to_string(),
                    health: 60.0,
                },
            ],
            // data: motor_boat.json noiseRadiusIdleM
            noise_radius_idle_m: 30.0,
            // data: motor_boat.json noiseRadiusFullM
            noise_radius_full_m: 90.0,
            // data: motor_boat.json noiseIntervalSec
            noise_interval_sec: 0.5,
            // data: motor_boat.json foundRadiusM
            found_radius_m: 25.0,
            // data: motor_boat.json modelOriginBelowWaterlineM
            model_origin_below_waterline_m: 0.32,
            // data: motor_boat.json seatOffsetM
            seat_offset_m: [0.0, -0.112, -0.23],
            // data: motor_boat.json chaseCamDistanceM
            chase_cam_distance_m: 6.0,
            // data: motor_boat.json chaseCamHeightM
            chase_cam_height_m: 2.6,
            hull: BoatConfig::default(),
        }
    }
}

impl MotorConfig {
    /// Reads `data/motor_boat.json` and the hull from `data/boats.json`.
    pub fn from_repo() -> Result<Self, Box<dyn std::error::Error>> {
        let path = paths::repo_path("data/motor_boat.json");
        let mut cfg = Self::load(&path)?;
        cfg.hull = BoatConfig::from_repo()?;
        Ok(cfg)
    }

    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let text = std::fs::read_to_string(path)?;
        Self::from_json(&text).map_err(|e| Box::new(e) as Box<dyn std::error::Error>)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}
