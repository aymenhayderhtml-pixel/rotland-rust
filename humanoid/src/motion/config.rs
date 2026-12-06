use super::*;

/// Tuning values for directional movement, leaning and turn-in-place from `data/motion.json`.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct MotionConfig {
    pub version: u32,
    pub direction_rate: f32,
    pub strafe_speed_scale: f32,
    pub back_speed_scale: f32,
    pub min_move_speed: f32,
    pub lean_max_deg: f32,
    pub lean_per_rad_per_sec: f32,
    pub lean_rate: f32,
    pub accel_lean_deg: f32,
    pub accel_lean_per_mps2: f32,
    pub stop_settle_deg: f32,
    pub turn_in_place_deg_per_sec: f32,
    pub turn_step_rate: f32,
    pub max_yaw_rate_rad: f32,
}

impl Default for MotionConfig {
    fn default() -> Self {
        Self {
            version: 1,                     // data: motion.json version
            direction_rate: 10.0,           // data: motion.json directionRate
            strafe_speed_scale: 0.85,       // data: motion.json strafeSpeedScale
            back_speed_scale: 0.8,          // data: motion.json backSpeedScale
            min_move_speed: 0.25,           // data: motion.json minMoveSpeed
            lean_max_deg: 9.0,              // data: motion.json leanMaxDeg
            lean_per_rad_per_sec: 3.5,      // data: motion.json leanPerRadPerSec
            lean_rate: 8.0,                 // data: motion.json leanRate
            accel_lean_deg: 6.0,            // data: motion.json accelLeanDeg
            accel_lean_per_mps2: 0.35,      // data: motion.json accelLeanPerMps2
            stop_settle_deg: 3.0,           // data: motion.json stopSettleDeg
            turn_in_place_deg_per_sec: 45.0, // data: motion.json turnInPlaceDegPerSec
            turn_step_rate: 8.0,            // data: motion.json turnStepRate
            max_yaw_rate_rad: 8.0,          // data: motion.json maxYawRateRad
        }
    }
}

impl MotionConfig {
    /// Parses a `MotionConfig` from JSON text.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Loads and caches the shared `data/motion.json` config, falling back to defaults.
    pub fn load_shared() -> &'static MotionConfig {
        static CONFIG: OnceLock<MotionConfig> = OnceLock::new();
        CONFIG.get_or_init(|| {
            for path in ["data/motion.json", "../data/motion.json"] {
                if let Ok(text) = std::fs::read_to_string(path)
                    && let Ok(cfg) = Self::from_json(&text)
                {
                    return cfg;
                }
            }
            Self::default()
        })
    }
}
