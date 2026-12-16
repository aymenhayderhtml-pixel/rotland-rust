//! Cart tuning, loaded from `data/carts.json`.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Everything from `data/carts.json`: how the hand cart and the car trailer follow,
/// how big their storage is, and which models they draw.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct CartConfig {
    /// How far behind the player the hand cart trails, in metres.
    pub hand_pull_distance_m: f32,
    /// Fastest the hand cart is pulled toward its spot, in m/s (no snapping).
    pub hand_max_speed_mps: f32,
    /// Walk speed multiplier while pulling the hand cart (no sprint).
    pub hand_walk_mul: f32,
    /// Cart centre to the middle of its two grips, forward along the cart (model: -z), metres.
    pub hand_grip_forward_m: f32,
    /// Half the gap between the two grips, metres.
    pub hand_grip_half_width_m: f32,
    /// Grip height above the ground under the cart, metres.
    pub hand_grip_height_m: f32,
    /// Storage slots of the hand cart.
    pub hand_slots: usize,
    /// Storage weight limit of the hand cart, in kg.
    pub hand_max_weight: f32,
    /// Gap between the car's rear point and the trailer's centre.
    pub trailer_hitch_gap_m: f32,
    /// Fastest the trailer is pulled toward its spot, in m/s (a car is quick).
    pub trailer_max_speed_mps: f32,
    /// How quickly the trailer's yaw follows the car's (1/s).
    pub trailer_yaw_lerp: f32,
    /// Storage slots of the car trailer.
    pub trailer_slots: usize,
    /// Storage weight limit of the car trailer, in kg.
    pub trailer_max_weight: f32,
    /// How far the E prompt works from a cart, in metres.
    pub interact_range_m: f32,
    /// How close a car must be for the trailer to hook on, in metres.
    pub hitch_range_m: f32,
    /// Pack model name of the hand cart.
    pub hand_model: String,
    /// Pack model name of the car trailer.
    pub trailer_model: String,
    /// Id of the one hand cart (its save record and storage key).
    pub hand_id: String,
    /// Id of the one car trailer (its save record and storage key).
    pub trailer_id: String,
}

impl Default for CartConfig {
    fn default() -> Self {
        Self {
            hand_pull_distance_m: 1.5,           // data: carts.json handPullDistanceM
            hand_max_speed_mps: 8.0,             // data: carts.json handMaxSpeedMps
            hand_walk_mul: 0.65,                 // data: carts.json handWalkMul
            hand_grip_forward_m: 1.45,           // data: carts.json handGripForwardM
            hand_grip_half_width_m: 0.28,        // data: carts.json handGripHalfWidthM
            hand_grip_height_m: 0.90,            // data: carts.json handGripHeightM
            hand_slots: 36,                      // data: carts.json handSlots
            hand_max_weight: 350.0,              // data: carts.json handMaxWeight
            trailer_hitch_gap_m: 2.5,            // data: carts.json trailerHitchGapM
            trailer_max_speed_mps: 30.0,         // data: carts.json trailerMaxSpeedMps
            trailer_yaw_lerp: 5.0,               // data: carts.json trailerYawLerp
            trailer_slots: 48,                   // data: carts.json trailerSlots
            trailer_max_weight: 900.0,           // data: carts.json trailerMaxWeight
            interact_range_m: 3.0,               // data: carts.json interactRangeM
            hitch_range_m: 3.5,                  // data: carts.json hitchRangeM
            hand_model: "hand_cart".into(),      // data: carts.json handModel
            trailer_model: "car_trailer".into(), // data: carts.json trailerModel
            hand_id: "hand_cart".into(),         // data: carts.json handId
            trailer_id: "car_trailer".into(),    // data: carts.json trailerId
        }
    }
}

impl CartConfig {
    /// Loads `data/carts.json` from the repository root.
    pub fn from_repo() -> Result<Self, String> {
        Self::load(&paths::repo_path("data/carts.json"))
    }

    /// Reads a carts JSON file at `path`.
    pub fn load(path: &Path) -> Result<Self, String> {
        let raw = std::fs::read_to_string(path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_json(&raw)
    }

    /// Parses cart configuration from JSON text.
    pub fn from_json(raw: &str) -> Result<Self, String> {
        serde_json::from_str(raw).map_err(|e| format!("invalid carts.json: {e}"))
    }
}
