//! Glue for rafts, skiffs and docks (V6): holds the placed vehicles, steps the one being driven,
//! and turns them to and from the save value. Pure rules live in `game_player::rafts`.

use game_player::rafts::{Dock, Raft, RaftKind, RaftStep, RaftsConfig, is_parked, step};
use glam::Vec2;
use world::LakeLayout;

pub mod ride;

/// The save key for rafts (systems.extra "rafts").
pub const KEY: &str = "rafts";

/// Everything placed in the world for rafts.
#[derive(Clone, Debug, Default)]
pub struct RaftWorld {
    pub rafts: Vec<Raft>,
    pub docks: Vec<Dock>,
    /// The tuning from `data/rafts.json` (defaults when the file does not load).
    pub cfg: RaftsConfig,
}

impl RaftWorld {
    /// Loads the tuning, then the saved rafts and docks when a save value exists.
    pub fn new(saved: Option<&serde_json::Value>) -> Self {
        let cfg = RaftsConfig::from_repo().unwrap_or_else(|e| {
            log::warn!("rafts.json not loaded, using defaults: {e}");
            RaftsConfig::default()
        });
        let (rafts, docks) = match saved {
            Some(v) => game_player::rafts::from_value(v),
            None => (Vec::new(), Vec::new()),
        };
        Self { rafts, docks, cfg }
    }

    /// The save value for the `rafts` key.
    pub fn to_save(&self) -> serde_json::Value {
        game_player::rafts::to_value(&self.rafts, &self.docks)
    }

    /// Adds a new raft of this kind at a point on the water.
    pub fn spawn(&mut self, id: &str, kind: RaftKind, pos: Vec2, yaw: f32) {
        self.rafts.push(Raft { id: id.to_string(), kind, pos, yaw, speed: 0.0 });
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

    /// Ids of the rafts parked at any dock.
    pub fn parked_ids(&self) -> Vec<String> {
        self.rafts
            .iter()
            .filter(|r| self.docks.iter().any(|d| is_parked(r.pos, d, &self.cfg.dock)))
            .map(|r| r.id.clone())
            .collect()
    }

    /// The position of the raft with this id.
    pub fn pos_of(&self, id: &str) -> Option<Vec2> {
        self.rafts.iter().find(|r| r.id == id).map(|r| r.pos)
    }
}
