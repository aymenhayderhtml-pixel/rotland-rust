//! Glue for rafts, skiffs and docks (V6): holds the placed vehicles and their holds, steps the one
//! being driven, and turns them to and from the save value. Pure rules live in `game_player::rafts`.

use std::collections::BTreeMap;

use game::{Inventory, InventorySaveData};
use game_player::rafts::{Dock, Raft, RaftKind, RaftStep, RaftsConfig, is_parked as at_dock, step};
use glam::{Vec2, Vec3};
use serde_json::Value;
use world::LakeLayout;

use crate::storage_hold::HoldKey;

pub mod place;
pub mod ride;
mod render;

pub(crate) use render::raft_parts;

/// The save key for rafts (systems.extra "rafts").
pub const KEY: &str = "rafts";

/// Inside the same save value: one hold per raft id (`{"<id>": {"stacks": [...]}}`).
pub const HOLDS_KEY: &str = "holds";

/// A raft slower than this counts as parked, so its hold can be opened without a dock.
// new: DECISIONS 2026-12-11 (V10 RD: "parked" = tied at a dock or standing still)
pub const PARKED_SPEED_MPS: f32 = 0.1;

/// Everything placed in the world for rafts.
#[derive(Clone, Debug, Default)]
pub struct RaftWorld {
    pub rafts: Vec<Raft>,
    pub docks: Vec<Dock>,
    /// One hold per raft id (the trunk screen's storage), saved inside the same "rafts" value.
    pub holds: BTreeMap<String, Inventory>,
    /// The tuning from `data/rafts.json` (defaults when the file does not load).
    pub cfg: RaftsConfig,
    /// Tap or hold E at a parked raft (tap boards, hold opens the hold).
    pub e_hold: HoldKey,
}

impl RaftWorld {
    /// Loads the tuning, then the saved rafts, docks and holds when a save value exists.
    pub fn new(saved: Option<&Value>) -> Self {
        let cfg = RaftsConfig::from_repo().unwrap_or_else(|e| {
            log::warn!("rafts.json not loaded, using defaults: {e}");
            RaftsConfig::default()
        });
        let (rafts, docks) = match saved {
            Some(v) => game_player::rafts::from_value(v),
            None => (Vec::new(), Vec::new()),
        };
        let mut holds: BTreeMap<String, Inventory> = BTreeMap::new();
        if let Some(map) = saved.and_then(|v| v.get(HOLDS_KEY))
            && let Ok(saved_holds) = serde_json::from_value::<BTreeMap<String, InventorySaveData>>(map.clone())
        {
            for (id, data) in saved_holds {
                if let Some(raft) = rafts.iter().find(|r| r.id == id) {
                    let mut inv = Self::empty_hold(&cfg, raft.kind);
                    data.read_into_inventory(&mut inv);
                    holds.insert(id, inv);
                }
            }
        }
        for raft in &rafts {
            holds.entry(raft.id.clone()).or_insert_with(|| Self::empty_hold(&cfg, raft.kind));
        }
        Self { rafts, docks, holds, cfg, e_hold: HoldKey::default() }
    }

    /// The save value for the `rafts` key (rafts, docks and their holds).
    pub fn to_save(&self) -> Value {
        let mut value = game_player::rafts::to_value(&self.rafts, &self.docks);
        let holds: BTreeMap<String, Value> = self
            .holds
            .iter()
            .map(|(id, inv)| (id.clone(), serde_json::to_value(inv.save()).unwrap_or(Value::Null)))
            .collect();
        if let Value::Object(map) = &mut value {
            map.insert(HOLDS_KEY.to_string(), serde_json::to_value(holds).unwrap_or(Value::Null));
        }
        value
    }

    /// An empty hold sized by the raft kind.
    fn empty_hold(cfg: &RaftsConfig, kind: RaftKind) -> Inventory {
        let t = kind.tuning(cfg);
        Inventory::with_capacity(t.hold_slots, t.hold_max_weight)
    }

    /// Adds a new raft of this kind at a point on the water.
    pub fn spawn(&mut self, id: &str, kind: RaftKind, pos: Vec2, yaw: f32) {
        self.holds.insert(id.to_string(), Self::empty_hold(&self.cfg, kind));
        self.rafts.push(Raft { id: id.to_string(), kind, pos, yaw, speed: 0.0 });
    }

    /// Adds a raft with the next free id (`raft_cargo_0`, `raft_skiff_1`, ...). Returns the id.
    pub fn spawn_next(&mut self, kind: RaftKind, pos: Vec2, yaw: f32) -> String {
        let prefix = format!("raft_{}_", kind.id_prefix());
        let mut n = 0;
        loop {
            let id = format!("{prefix}{n}");
            if !self.rafts.iter().any(|r| r.id == id) {
                self.spawn(&id, kind, pos, yaw);
                return id;
            }
            n += 1;
        }
    }

    /// One cargo raft and one skiff on the lake, a little off its centre (new world only).
    pub fn spawn_starters(&mut self, lake: &LakeLayout) {
        let offsets = [Vec2::new(12.0, 0.0), Vec2::new(-12.0, 0.0), Vec2::new(0.0, 12.0), Vec2::ZERO];
        let kinds = [("raft_cargo_0", RaftKind::Cargo), ("raft_skiff_0", RaftKind::Skiff)];
        let mut found = offsets.iter().map(|o| lake.center + *o).filter(|p| lake.depth_at(*p) > 0.5);
        for (id, kind) in kinds {
            if self.rafts.iter().any(|r| r.id == id) {
                continue;
            }
            if let Some(p) = found.next() {
                self.spawn(id, kind, p, 0.0);
            }
        }
    }

    /// Steps the raft with this id. Returns `None` when no raft has that id.
    pub fn drive(
        &mut self,
        id: &str,
        controls: game_player::rafts::RaftControls,
        dt: f32,
        is_water: &dyn Fn(Vec2) -> bool,
    ) -> Option<RaftStep> {
        let cfg = self.cfg;
        let raft = self.rafts.iter_mut().find(|r| r.id == id)?;
        let tuning = raft.kind.tuning(&cfg);
        Some(step(raft, controls, dt, tuning, is_water))
    }

    /// The position of the raft with this id.
    pub fn pos_of(&self, id: &str) -> Option<Vec2> {
        self.rafts.iter().find(|r| r.id == id).map(|r| r.pos)
    }

    /// Height of the raft deck (where the rider sits) at this water level.
    pub fn deck_y(&self, id: &str, water_level: f32) -> Option<f32> {
        let raft = self.rafts.iter().find(|r| r.id == id)?;
        Some(water_level + raft.kind.tuning(&self.cfg).deck_height_m)
    }

    /// True when the raft is tied at a dock or standing still: its hold may be opened.
    pub fn is_parked(&self, id: &str) -> bool {
        let Some(raft) = self.rafts.iter().find(|r| r.id == id) else {
            return false;
        };
        raft.speed.abs() < PARKED_SPEED_MPS
            || self.docks.iter().any(|d| at_dock(raft.pos, d, &self.cfg.dock))
    }

    /// Adds a dock under a placed dock build part (position on XZ, yaw).
    pub fn add_dock(&mut self, pos: Vec3, yaw: f32) {
        let mut n = self.docks.len();
        while self.docks.iter().any(|d| d.id == format!("dock_{n}")) {
            n += 1;
        }
        self.docks.push(Dock { id: format!("dock_{n}"), pos: Vec2::new(pos.x, pos.z), yaw });
    }

    /// Removes the dock a removed build part stood on (within 1 m on XZ).
    pub fn remove_dock_near(&mut self, pos: Vec3) {
        let at = Vec2::new(pos.x, pos.z);
        // new: DECISIONS 2026-12-11 (1 m tolerance: the part position is exact, this only guards drift)
        self.docks.retain(|d| d.pos.distance(at) > 1.0);
    }

    /// The hold of a raft, made on first use (the trunk screen moves items into it).
    pub fn hold_mut(&mut self, id: &str) -> Option<&mut Inventory> {
        let kind = self.rafts.iter().find(|r| r.id == id)?.kind;
        let slots = kind.tuning(&self.cfg).hold_slots;
        let weight = kind.tuning(&self.cfg).hold_max_weight;
        Some(self.holds.entry(id.to_string()).or_insert_with(|| {
            Inventory::with_capacity(slots, weight)
        }))
    }

    /// The hold of a raft for reading (the trunk screen's list).
    pub fn hold_ref(&self, id: &str) -> Option<&Inventory> {
        if !self.rafts.iter().any(|r| r.id == id) {
            return None;
        }
        self.holds.get(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spawn_next_gives_unique_ids_and_a_hold() {
        let mut w = RaftWorld::default();
        let a = w.spawn_next(RaftKind::Skiff, Vec2::ZERO, 0.0);
        let b = w.spawn_next(RaftKind::Skiff, Vec2::ZERO, 0.0);
        assert_ne!(a, b, "each raft gets its own id");
        assert!(w.hold_ref(&a).is_some(), "a spawned raft has a hold");
        assert!(w.is_parked(&a), "a new raft stands still");
    }

    #[test]
    fn holds_round_trip_through_the_save_value() {
        let mut w = RaftWorld::default();
        let id = w.spawn_next(RaftKind::Cargo, Vec2::new(1.0, 2.0), 0.0);
        w.hold_mut(&id).expect("hold").add("wood", 3);
        let value = w.to_save();
        let back = RaftWorld::new(Some(&value));
        assert_eq!(back.rafts.len(), 1);
        assert_eq!(back.hold_ref(&id).map(|h| h.count("wood")), Some(3));
        assert_eq!(back.pos_of(&id), Some(Vec2::new(1.0, 2.0)));
    }

    #[test]
    fn docks_follow_the_build_parts() {
        let mut w = RaftWorld::default();
        w.add_dock(Vec3::new(5.0, 0.0, 5.0), 0.0);
        assert_eq!(w.docks.len(), 1);
        w.remove_dock_near(Vec3::new(5.0, 0.0, 5.0));
        assert!(w.docks.is_empty(), "removing the part removes the dock");
    }
}
