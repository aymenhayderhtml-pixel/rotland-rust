use super::*;

const FOOT_IK_JSON_PATH: &str = "data/foot_ik.json";
const EMBEDDED_FOOT_IK_JSON: &str = include_str!("../../../data/foot_ik.json");

/// Tuning values for foot placement IK loaded from `data/foot_ik.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FootIkConfig {
    pub version: u32,
    pub enabled: bool,
    pub ray_up: f32,
    pub ray_down: f32,
    pub foot_height: f32,
    pub max_foot_lift: f32,
    pub max_hip_drop: f32,
    pub max_foot_tilt_deg: f32,
    pub foot_rate: f32,
    pub hip_rate: f32,
    pub weight_rate: f32,
    pub swing_lift_threshold: f32,
    pub max_speed_full_weight: f32,
    pub min_weight_at_run: f32,
}

impl Default for FootIkConfig {
    fn default() -> Self {
        Self {
            version: 1, // data: foot_ik.json version
            enabled: true, // data: foot_ik.json enabled
            ray_up: 0.6, // data: foot_ik.json rayUp
            ray_down: 0.9, // data: foot_ik.json rayDown
            foot_height: 0.07, // data: foot_ik.json footHeight
            max_foot_lift: 0.45, // data: foot_ik.json maxFootLift
            max_hip_drop: 0.32, // data: foot_ik.json maxHipDrop
            max_foot_tilt_deg: 28.0, // data: foot_ik.json maxFootTiltDeg
            foot_rate: 16.0, // data: foot_ik.json footRate
            hip_rate: 10.0, // data: foot_ik.json hipRate
            weight_rate: 8.0, // data: foot_ik.json weightRate
            swing_lift_threshold: 0.07, // data: foot_ik.json swingLiftThreshold
            max_speed_full_weight: 4.0, // data: foot_ik.json maxSpeedFullWeight
            min_weight_at_run: 0.0, // data: foot_ik.json minWeightAtRun
        }
    }
}

impl FootIkConfig {
    /// Parses a [`FootIkConfig`] from JSON text.
    pub fn from_json(text: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(text)
    }

    /// Loads and caches the shared tuning from `data/foot_ik.json`.
    pub fn load_shared() -> &'static FootIkConfig {
        static SHARED: OnceLock<FootIkConfig> = OnceLock::new();
        SHARED.get_or_init(|| {
            std::fs::read_to_string(FOOT_IK_JSON_PATH)
                .ok()
                .and_then(|text| Self::from_json(&text).ok())
                .or_else(|| Self::from_json(EMBEDDED_FOOT_IK_JSON).ok())
                .unwrap_or_default()
        })
    }
}
