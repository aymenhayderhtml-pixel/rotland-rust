//! Placed traps and the `traps` save.

use glam::Vec3;
use serde_json::json;

use super::config::TrapConfigData;

/// Save key in `systems.extra` for the placed traps.
pub const TRAPS_SAVE_ID: &str = "traps";

/// One trap placed in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct Trap {
    pub id: u64,
    /// Trap kind id (a key of `TrapConfigData::kinds`).
    pub kind: String,
    pub position: Vec3,
    pub yaw: f32,
    /// Triggers left (it is spent at 0).
    pub uses_left: u32,
    /// Loaded ammo (turrets).
    pub ammo: u32,
    /// Seconds until it may trigger again.
    pub cooldown: f32,
    /// Seconds the flare keeps burning (0 for other traps).
    pub burning_s: f32,
}

/// Every placed trap, with ids that stay unique across saves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Traps {
    pub list: Vec<Trap>,
    next_id: u64,
}

impl Traps {
    /// Places a trap of `kind` (from the data) at a spot. None when the kind is unknown.
    pub fn place(
        &mut self,
        kind: &str,
        cfg: &TrapConfigData,
        position: Vec3,
        yaw: f32,
    ) -> Option<u64> {
        let def = cfg.kinds.get(kind)?;
        let id = self.next_id;
        self.next_id += 1;
        self.list.push(Trap {
            id,
            kind: kind.to_string(),
            position,
            yaw,
            uses_left: def.uses,
            ammo: 0,
            cooldown: 0.0,
            burning_s: 0.0,
        });
        Some(id)
    }

    /// Drops the trap with this id.
    pub fn remove(&mut self, id: u64) -> Option<Trap> {
        let index = self.list.iter().position(|t| t.id == id)?;
        Some(self.list.remove(index))
    }

    /// Drops the trap nearest `at` within `max_dist`.
    pub fn remove_nearest(&mut self, at: Vec3, max_dist: f32) -> Option<Trap> {
        let mut best: Option<(usize, f32)> = None;
        for (i, trap) in self.list.iter().enumerate() {
            let d = trap.position.distance(at);
            if d <= max_dist && best.is_none_or(|(_, bd)| d < bd) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| self.list.remove(i))
    }

    /// True when no trap is placed.
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    /// How many traps are placed.
    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// The save value stored under [`TRAPS_SAVE_ID`].
    pub fn to_save(&self) -> serde_json::Value {
        let traps: Vec<serde_json::Value> = self
            .list
            .iter()
            .map(|t| {
                json!({
                    "id": t.id,
                    "kind": t.kind,
                    "pos": [t.position.x, t.position.y, t.position.z],
                    "yaw": t.yaw,
                    "uses": t.uses_left,
                    "ammo": t.ammo,
                    "burning": t.burning_s,
                })
            })
            .collect();
        json!({ "nextId": self.next_id, "traps": traps })
    }

    /// Restores the placed traps. Bad entries are skipped.
    pub fn load_save(&mut self, value: &serde_json::Value) {
        self.list.clear();
        let mut max_id = 0u64;
        if let Some(arr) = value.get("traps").and_then(|v| v.as_array()) {
            for entry in arr {
                let Some(kind) = entry.get("kind").and_then(|v| v.as_str()) else {
                    continue;
                };
                let axis = |i: usize| {
                    entry
                        .get("pos")
                        .and_then(|p| p.get(i))
                        .and_then(|v| v.as_f64())
                        .unwrap_or(0.0) as f32
                };
                let id = entry
                    .get("id")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(max_id + 1);
                max_id = max_id.max(id);
                self.list.push(Trap {
                    id,
                    kind: kind.to_string(),
                    position: Vec3::new(axis(0), axis(1), axis(2)),
                    yaw: entry.get("yaw").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                    uses_left: entry.get("uses").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                    ammo: entry.get("ammo").and_then(|v| v.as_u64()).unwrap_or(0) as u32,
                    cooldown: 0.0,
                    burning_s: entry.get("burning").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32,
                });
            }
        }
        let saved_next = value.get("nextId").and_then(|v| v.as_u64());
        self.next_id = if self.list.is_empty() {
            saved_next.unwrap_or(0)
        } else {
            saved_next.unwrap_or(max_id + 1).max(max_id + 1)
        };
    }
}
