//! Rowing boat tuning, loaded from `data/boats.json`.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Zombie rules for the water around a boat.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ZombieWade {
    pub max_depth_m: f32,
    pub grab_reach_m: f32,
}

impl Default for ZombieWade {
    fn default() -> Self {
        Self {
            // data: boats.json zombieWade.maxDepthM
            max_depth_m: 0.5,
            // data: boats.json zombieWade.grabReachM
            grab_reach_m: 1.5,
        }
    }
}

/// Configuration for rowing boats.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BoatConfig {
    pub cruise_speed_mps: f32,
    pub turn_rate_deg_per_sec: f32,
    pub accel_mps2: f32,
    pub brake_mps2: f32,
    pub reverse_speed_mps: f32,
    pub hull_half_width_m: f32,
    pub hull_half_length_m: f32,
    pub min_water_depth_m: f32,
    pub get_in_range_m: f32,
    pub get_out_range_m: f32,
    pub seat_offset_m: [f32; 3],
    pub chase_cam_distance_m: f32,
    pub chase_cam_height_m: f32,
    pub noise_radius_m: f32,
    pub zombie_wade: ZombieWade,
    pub dock_spot_clearance_m: f32,
}

impl Default for BoatConfig {
    fn default() -> Self {
        Self {
            // data: boats.json cruiseSpeedMps
            cruise_speed_mps: 2.5,
            // data: boats.json turnRateDegPerSec
            turn_rate_deg_per_sec: 40.0,
            // data: boats.json accelMps2
            accel_mps2: 1.2,
            // data: boats.json brakeMps2
            brake_mps2: 2.0,
            // data: boats.json reverseSpeedMps
            reverse_speed_mps: 1.0,
            // data: boats.json hullHalfWidthM
            hull_half_width_m: 0.7,
            // data: boats.json hullHalfLengthM
            hull_half_length_m: 2.0,
            // data: boats.json minWaterDepthM
            min_water_depth_m: 0.1,
            // data: boats.json getInRangeM
            get_in_range_m: 2.5,
            // data: boats.json getOutRangeM
            get_out_range_m: 3.0,
            // data: boats.json seatOffsetM
            seat_offset_m: [0.0, -0.15, 0.0],
            // data: boats.json chaseCamDistanceM
            chase_cam_distance_m: 4.5,
            // data: boats.json chaseCamHeightM
            chase_cam_height_m: 2.2,
            // data: boats.json noiseRadiusM
            noise_radius_m: 0.0,
            zombie_wade: ZombieWade::default(),
            // data: boats.json dockSpotClearanceM
            dock_spot_clearance_m: 0.2,
        }
    }
}

impl BoatConfig {
    pub fn from_repo() -> Result<Self, Box<dyn std::error::Error>> {
        let path = paths::repo_path("data/boats.json");
        Self::load(&path)
    }

    pub fn load(path: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let text = std::fs::read_to_string(path)?;
        Self::from_json(&text).map_err(|e| Box::new(e) as Box<dyn std::error::Error>)
    }

    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }
}
