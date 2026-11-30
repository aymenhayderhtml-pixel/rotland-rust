//! Boat save data: where each boat was left. Missing or bad data gives the dock spots.
//! The motor boat record also keeps its repair, fuel and found state.

use glam::Vec2;
use serde::{Deserialize, Deserializer, Serialize, de::DeserializeOwned};
use serde_json::Value;
use world::LakeLayout;

use super::config::BoatConfig;
use super::kind::{BoatKind, MOTOR_BOAT_ID};
use super::motion::Boat;
use super::motor_state::MotorState;
use super::seat::dock_spots;

/// Reads an optional motor field. A value that does not fit gives `None` (never an error), so one
/// bad motor value cannot lose the rowing boats.
fn lenient<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: DeserializeOwned,
{
    let v = Option::<Value>::deserialize(d)?;
    Ok(v.and_then(|v| serde_json::from_value::<T>(v).ok()))
}

/// One saved boat. Height is not saved (it comes from `float_y`). The motor fields are only
/// written for the motor boat; rowing records keep the old four fields.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoatRecord {
    pub id: String,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Option::is_none"
    )]
    pub repaired: Option<bool>,
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Option::is_none"
    )]
    pub fuel: Option<f32>,
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Option::is_none"
    )]
    pub health: Option<f32>,
    #[serde(
        default,
        deserialize_with = "lenient",
        skip_serializing_if = "Option::is_none"
    )]
    pub found: Option<bool>,
}

/// The `systems.extra["boats"]` value.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct BoatSave {
    pub boats: Vec<BoatRecord>,
}

/// Boats from a save value (rowing and motor, in saved order). `None` (old save) or a bad value
/// gives the dock spots. A save with no motor record gives no motor boat: the caller adds the
/// wreck at the island.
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

/// The motor state from a save value. `None` when the save has no motor record.
pub fn restore_motor(save: Option<&Value>) -> Option<MotorState> {
    let parsed = save.and_then(|v| serde_json::from_value::<BoatSave>(v.clone()).ok())?;
    parsed
        .boats
        .iter()
        .find(|r| r.id == MOTOR_BOAT_ID)
        .map(motor_from_record)
}

/// The motor state of a record. Missing fields make a wreck (not repaired, no fuel or health).
pub fn motor_from_record(record: &BoatRecord) -> MotorState {
    MotorState {
        repaired: record.repaired.unwrap_or(false),
        health: record.health.unwrap_or(0.0).max(0.0),
        fuel: record.fuel.unwrap_or(0.0).max(0.0),
        found: record.found.unwrap_or(false),
    }
}

/// The save record of the motor boat.
pub fn motor_record(state: &MotorState, boat: &Boat) -> BoatRecord {
    BoatRecord {
        id: MOTOR_BOAT_ID.to_string(),
        x: boat.pos.x,
        z: boat.pos.y,
        yaw: boat.yaw,
        repaired: Some(state.repaired),
        fuel: Some(state.fuel),
        health: Some(state.health),
        found: Some(state.found),
    }
}

/// A rowing boat's save record (the old four fields only).
fn plain_record(boat: &Boat) -> BoatRecord {
    BoatRecord {
        id: boat.id.clone(),
        x: boat.pos.x,
        z: boat.pos.y,
        yaw: boat.yaw,
        ..BoatRecord::default()
    }
}

/// The save value for the current boats (rowing only; no motor state).
pub fn to_json(boats: &[Boat]) -> Value {
    let save = BoatSave {
        boats: boats.iter().map(plain_record).collect(),
    };
    serde_json::to_value(&save).unwrap_or(Value::Null)
}

/// The save value for the current boats, with the motor state written for the motor boat.
pub fn to_json_with_motor(boats: &[Boat], motor: &MotorState) -> Value {
    let save = BoatSave {
        boats: boats
            .iter()
            .map(|b| match BoatKind::of(&b.id) {
                BoatKind::Motor => motor_record(motor, b),
                BoatKind::Rowing => plain_record(b),
            })
            .collect(),
    };
    serde_json::to_value(&save).unwrap_or(Value::Null)
}
