//! List-based serialization for tamed horses and tamed wild-horse UIDs.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::state::{HorseCoat, HorseMode, TamedHorse};

/// Key inside `systems.extra` for saved horses (`extra["horses"]`).
pub const HORSE_SAVE_ID: &str = "horses";

/// Serializable snapshot of one tamed horse.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HorseRecord {
    pub id: u64,
    pub wild_uid: Option<u64>,
    pub coat: HorseCoat,
    pub name: String,
    pub mode: HorseMode,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
}

impl HorseRecord {
    /// Builds a save record from a live `TamedHorse`.
    pub fn from_horse(h: &TamedHorse) -> Self {
        Self {
            id: h.id,
            wild_uid: h.wild_uid,
            coat: h.coat,
            name: h.name.clone(),
            mode: h.mode,
            x: h.position.x,
            y: h.position.y,
            z: h.position.z,
            yaw: h.yaw,
        }
    }

    /// Reconstructs a `TamedHorse` from a saved record in idle rest pose.
    pub fn to_horse(&self) -> TamedHorse {
        TamedHorse {
            id: self.id,
            wild_uid: self.wild_uid,
            coat: self.coat,
            name: self.name.clone(),
            mode: self.mode,
            position: Vec3::new(self.x, self.y, self.z),
            yaw: self.yaw,
            clip: "idle".to_string(),
            speed: 0.0,
        }
    }
}

/// Complete saved horse state (`extra["horses"]`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HorseSaveData {
    pub horses: Vec<HorseRecord>,
    pub tamed_wild_ids: Vec<u64>,
}

/// Serializes the tamed horse list and `tamed_wild_ids` into JSON for `systems.extra["horses"]`.
pub fn to_save(horses: &[TamedHorse], tamed_wild_ids: &[u64]) -> serde_json::Value {
    let data = HorseSaveData {
        horses: horses.iter().map(HorseRecord::from_horse).collect(),
        tamed_wild_ids: tamed_wild_ids.to_vec(),
    };
    serde_json::to_value(data).unwrap_or_else(|_| serde_json::json!({}))
}

/// Restores horse save data from JSON, tolerating missing, empty, or malformed fields safely.
pub fn from_save(val: &serde_json::Value) -> HorseSaveData {
    let Some(obj) = val.as_object() else {
        return HorseSaveData::default();
    };

    let horses = obj
        .get("horses")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(parse_record).collect())
        .unwrap_or_default();

    let tamed_wild_ids = obj
        .get("tamed_wild_ids")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|v| v.as_u64()).collect())
        .unwrap_or_default();

    HorseSaveData {
        horses,
        tamed_wild_ids,
    }
}

fn parse_record(val: &serde_json::Value) -> Option<HorseRecord> {
    if let Ok(rec) = serde_json::from_value::<HorseRecord>(val.clone())
        && rec.x.is_finite()
        && rec.y.is_finite()
        && rec.z.is_finite()
        && rec.yaw.is_finite()
    {
        return Some(rec);
    }

    let obj = val.as_object()?;
    let finite_f32 = |key: &str| -> f32 {
        obj.get(key)
            .and_then(|v| v.as_f64())
            .map(|v| v as f32)
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
    };
    Some(HorseRecord {
        id: obj.get("id").and_then(|v| v.as_u64()).unwrap_or(0),
        wild_uid: obj.get("wild_uid").and_then(|v| v.as_u64()),
        coat: obj
            .get("coat")
            .and_then(|v| v.as_str())
            .map(HorseCoat::from_str_loose)
            .unwrap_or_default(),
        name: obj
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
        mode: obj
            .get("mode")
            .and_then(|v| v.as_str())
            .map(HorseMode::from_str_loose)
            .unwrap_or_default(),
        x: finite_f32("x"),
        y: finite_f32("y"),
        z: finite_f32("z"),
        yaw: finite_f32("yaw"),
    })
}
