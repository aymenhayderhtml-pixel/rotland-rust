//! Boat save data: where each boat was left. Missing or bad data gives the dock spots.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use world::LakeLayout;

use super::config::BoatConfig;
use super::motion::Boat;
use super::seat::dock_spots;

/// One saved boat. Height is not saved (it comes from `float_y`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoatRecord {
    pub id: String,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}

/// The `systems.extra["boats"]` value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoatSave {
    pub boats: Vec<BoatRecord>,
}

/// Boats from a save value. `None` (old save) or a bad value gives the dock spots.
pub fn restore(save: Option<&Value>, lake: &LakeLayout, cfg: &BoatConfig) -> Vec<Boat> {
    let parsed = save.and_then(|v| serde_json::from_value::<BoatSave>(v.clone()).ok());
    match parsed {
        Some(data) => data
            .boats
            .into_iter()
            .map(|r| Boat {
                id: r.id,
                pos: Vec2::new(r.x, r.z),
                yaw: r.yaw,
                speed: 0.0,
            })
            .collect(),
        None => dock_spots(lake, cfg),
    }
}

/// The save value for the current boats.
pub fn to_json(boats: &[Boat]) -> Value {
    let save = BoatSave {
        boats: boats
            .iter()
            .map(|b| BoatRecord {
                id: b.id.clone(),
                x: b.pos.x,
                z: b.pos.y,
                yaw: b.yaw,
            })
            .collect(),
    };
    serde_json::to_value(&save).unwrap_or(Value::Null)
}
