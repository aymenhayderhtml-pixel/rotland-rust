//! Raft save data: where each raft and dock was left. Bad or missing data gives an empty list.

use glam::Vec2;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::dock::Dock;
use super::motion::{Raft, RaftKind};

/// One saved raft.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RaftRecord {
    pub id: String,
    pub kind: String,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}

/// One saved dock.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DockRecord {
    pub id: String,
    pub x: f32,
    pub z: f32,
    pub yaw: f32,
}

/// The save key is `rafts`. Each part is read on its own, so one bad part keeps the rest.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RaftSave {
    pub rafts: Vec<RaftRecord>,
    pub docks: Vec<DockRecord>,
}

fn kind_name(kind: RaftKind) -> &'static str {
    match kind {
        RaftKind::Cargo => "cargo",
        RaftKind::Skiff => "skiff",
    }
}

fn kind_from_name(name: &str) -> Option<RaftKind> {
    match name {
        "cargo" => Some(RaftKind::Cargo),
        "skiff" => Some(RaftKind::Skiff),
        _ => None,
    }
}

/// Builds the save value for the given rafts and docks.
pub fn to_value(rafts: &[Raft], docks: &[Dock]) -> Value {
    let save = RaftSave {
        rafts: rafts
            .iter()
            .map(|r| RaftRecord {
                id: r.id.clone(),
                kind: kind_name(r.kind).to_string(),
                x: r.pos.x,
                z: r.pos.y,
                yaw: r.yaw,
            })
            .collect(),
        docks: docks
            .iter()
            .map(|d| DockRecord { id: d.id.clone(), x: d.pos.x, z: d.pos.y, yaw: d.yaw })
            .collect(),
    };
    serde_json::to_value(save).unwrap_or(Value::Null)
}

/// Reads the rafts and docks back. A record with an unknown kind or bad numbers is skipped.
pub fn from_value(value: &Value) -> (Vec<Raft>, Vec<Dock>) {
    let rafts: Vec<RaftRecord> = value
        .get("rafts")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();
    let docks: Vec<DockRecord> = value
        .get("docks")
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();
    let rafts = rafts
        .into_iter()
        .filter_map(|r| {
            let kind = kind_from_name(&r.kind)?;
            if !(r.x.is_finite() && r.z.is_finite() && r.yaw.is_finite()) {
                return None;
            }
            Some(Raft { id: r.id, kind, pos: Vec2::new(r.x, r.z), yaw: r.yaw, speed: 0.0 })
        })
        .collect();
    let docks = docks
        .into_iter()
        .filter(|d| d.x.is_finite() && d.z.is_finite() && d.yaw.is_finite())
        .map(|d| Dock { id: d.id, pos: Vec2::new(d.x, d.z), yaw: d.yaw })
        .collect();
    (rafts, docks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_keeps_rafts_and_docks() {
        let rafts = vec![Raft { id: "a".into(), kind: RaftKind::Skiff, pos: Vec2::new(1.0, 2.0), yaw: 0.5, speed: 3.0 }];
        let docks = vec![Dock { id: "d".into(), pos: Vec2::new(4.0, 5.0), yaw: 1.0 }];
        let value = to_value(&rafts, &docks);
        let (r2, d2) = from_value(&value);
        assert_eq!(r2.len(), 1);
        assert_eq!(r2[0].kind, RaftKind::Skiff);
        assert_eq!(r2[0].pos, Vec2::new(1.0, 2.0));
        assert_eq!(r2[0].speed, 0.0);
        assert_eq!(d2, docks);
    }

    #[test]
    fn bad_records_are_skipped_not_fatal() {
        let value = serde_json::json!({
            "rafts": [{"id": "x", "kind": "submarine", "x": 0.0, "z": 0.0, "yaw": 0.0},
                      {"id": "ok", "kind": "cargo", "x": 1.0, "z": 1.0, "yaw": 0.0}],
            "docks": "nope"
        });
        let (rafts, docks) = from_value(&value);
        assert_eq!(rafts.len(), 1);
        assert_eq!(rafts[0].id, "ok");
        assert!(docks.is_empty());
    }
}
