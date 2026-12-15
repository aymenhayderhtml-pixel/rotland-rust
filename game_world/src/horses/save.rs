//! List-based serialization for tamed horses and tamed wild-horse UIDs.

use game_player::horse_gear::Breed;
use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::care::{FED_START, HorseCare};
use super::config::HorseConfig;
use super::danger::HorseHealth;
use super::state::{HorseCoat, HorseMode, TamedHorse};

/// Key inside `systems.extra` for saved horses (`extra["horses"]`).
pub const HORSE_SAVE_ID: &str = "horses";

/// Serde default of `fed`: a save from before R52 (no `fed` field) starts fed.
fn default_fed() -> f32 {
    FED_START
}

/// Serde default of `hp`: a save from before R53 has a healthy horse (max from `horse.json`).
fn default_hp() -> f32 {
    // data: horse.json maxHealth
    HorseConfig::default().max_health
}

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
    /// Fed value 0..100 (R52-06). Missing in old saves: starts fed.
    #[serde(default = "default_fed")]
    pub fed: f32,
    /// Saddle on (R52-06). Missing in old saves: not saddled.
    #[serde(default)]
    pub saddled: bool,
    /// Horse barding fitted (V10 V7). Missing in old saves: no barding.
    #[serde(default)]
    pub barded: bool,
    /// The horse's breed (V10 V7), seeded by its id. Missing in old saves: mustang.
    #[serde(default)]
    pub breed: Breed,
    /// Health 0..max (R53-09). Missing in old saves: full health.
    #[serde(default = "default_hp")]
    pub hp: f32,
    /// True when the horse died (its body is still there). Missing in old saves: alive.
    #[serde(default)]
    pub dead: bool,
    /// Seconds spent fleeing. Missing in old saves: not fleeing.
    #[serde(default)]
    pub flee_s: f32,
}

impl HorseRecord {
    /// Builds a save record from a live `TamedHorse` (with the default care: fed, no saddle).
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
            fed: FED_START,
            saddled: false,
            barded: false,
            breed: h.breed(),
            hp: default_hp(),
            dead: false,
            flee_s: 0.0,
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
    /// Care of the first horse (fed, saddle, name). Not written as its own key: it lives in the record.
    #[serde(skip)]
    pub care: HorseCare,
}

/// Serializes the tamed horse list and `tamed_wild_ids` into JSON for `systems.extra["horses"]`.
pub fn to_save(horses: &[TamedHorse], tamed_wild_ids: &[u64]) -> serde_json::Value {
    to_save_with_care(horses, tamed_wild_ids, &HorseCare::default())
}

/// Like `to_save`, and each record also keeps the horse's `fed` and `saddled` (R52-06). Health is full.
pub fn to_save_with_care(
    horses: &[TamedHorse],
    tamed_wild_ids: &[u64],
    care: &HorseCare,
) -> serde_json::Value {
    let full = HorseHealth::new(&super::danger::DangerConfig::default());
    to_save_with_health(horses, tamed_wild_ids, care, &full)
}

/// Like `to_save_with_care`, and each record also keeps the horse's `health` (`hp`, `dead`,
/// `flee_s`, R53-09).
pub fn to_save_with_health(
    horses: &[TamedHorse],
    tamed_wild_ids: &[u64],
    care: &HorseCare,
    health: &HorseHealth,
) -> serde_json::Value {
    let (hp, dead, flee_s) = health.to_saved();
    let records: Vec<HorseRecord> = horses
        .iter()
        .map(|h| HorseRecord {
            fed: care.fed,
            saddled: care.saddled,
            barded: care.barded,
            hp,
            dead,
            flee_s,
            ..HorseRecord::from_horse(h)
        })
        .collect();
    let data = HorseSaveData {
        horses: records,
        tamed_wild_ids: tamed_wild_ids.to_vec(),
        care: care.clone(),
    };
    serde_json::to_value(data).unwrap_or_else(|_| serde_json::json!({}))
}

/// Restores horse save data from JSON, tolerating missing, empty, or malformed fields safely.
pub fn from_save(val: &serde_json::Value) -> HorseSaveData {
    let Some(obj) = val.as_object() else {
        return HorseSaveData::default();
    };

    let horses: Vec<HorseRecord> = obj
        .get("horses")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(parse_record).collect())
        .unwrap_or_default();

    let tamed_wild_ids = obj
        .get("tamed_wild_ids")
        .and_then(|v| v.as_array())
        .map(|arr| arr.iter().filter_map(|v| v.as_u64()).collect())
        .unwrap_or_default();

    let care = horses
        .first()
        .map(|rec: &HorseRecord| HorseCare {
            fed: rec.fed,
            saddled: rec.saddled,
            barded: rec.barded,
            name: rec.name.clone(),
        })
        .unwrap_or_default();

    HorseSaveData {
        horses,
        tamed_wild_ids,
        care,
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
        fed: obj
            .get("fed")
            .and_then(|v| v.as_f64())
            .map(|v| v as f32)
            .filter(|v| v.is_finite())
            .unwrap_or_else(default_fed),
        saddled: obj.get("saddled").and_then(|v| v.as_bool()).unwrap_or(false),
        barded: obj.get("barded").and_then(|v| v.as_bool()).unwrap_or(false),
        breed: obj
            .get("breed")
            .and_then(|v| serde_json::from_value::<Breed>(v.clone()).ok())
            .unwrap_or_default(),
        hp: obj
            .get("hp")
            .and_then(|v| v.as_f64())
            .map(|v| v as f32)
            .filter(|v| v.is_finite())
            .unwrap_or_else(default_hp),
        dead: obj.get("dead").and_then(|v| v.as_bool()).unwrap_or(false),
        flee_s: finite_f32("flee_s"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn horse(id: u64) -> TamedHorse {
        TamedHorse {
            id,
            wild_uid: Some(id),
            coat: HorseCoat::Bay,
            name: "Bay".to_string(),
            mode: HorseMode::Follow,
            position: Vec3::new(1.0, 2.0, 3.0),
            yaw: 0.0,
            clip: "idle".to_string(),
            speed: 0.0,
        }
    }

    #[test]
    fn saved_breed_and_barding_round_trip() {
        let care = HorseCare { barded: true, ..HorseCare::default() };
        let json = to_save_with_care(&[horse(1)], &[], &care);
        let data = from_save(&json);
        assert_eq!(data.horses[0].breed, Breed::for_seed(1));
        assert!(data.care.barded);
    }

    #[test]
    fn old_save_without_breed_loads_as_mustang() {
        let old = serde_json::json!({"horses": [{"id": 7, "x": 0.0, "y": 0.0, "z": 0.0, "yaw": 0.0}]});
        let data = from_save(&old);
        assert_eq!(data.horses[0].breed, Breed::Mustang);
        assert!(!data.care.barded);
    }
}
