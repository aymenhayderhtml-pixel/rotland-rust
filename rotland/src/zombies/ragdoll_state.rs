//! State of the ragdolls (R86): which zombie has a live body, its joint offsets, and the last
//! joint pose of every ragdoll and corpse. Rules are in `game::ragdoll`; the frame steps are in
//! `ragdoll.rs`.

use std::collections::BTreeMap;
use std::sync::Arc;

use game::ragdoll::{sink_offset, RagdollConfig, RagdollPool, SettleTracker};
use glam::Mat4;
use physics::{RagdollId, RagdollWorld};

/// One zombie's body: live (driven by physics) or frozen (its last pose is kept).
pub enum RagdollBody {
    Active {
        phys: RagdollId,
        /// Segment that drives each rig joint (None: keeps its spawn matrix).
        anchors: Vec<Option<usize>>,
        /// Each joint's matrix relative to its anchor segment, captured at spawn.
        offsets: Vec<Mat4>,
        settle: SettleTracker,
    },
    Frozen,
}

/// Every ragdoll and corpse pose in the zombie world. Empty (and free) when `data/ragdoll.json`
/// does not load: then every death stays the cheap one.
pub struct RagdollSystem {
    pub(super) cfg: Option<Arc<RagdollConfig>>,
    pub(super) world: RagdollWorld,
    pub(super) pool: RagdollPool,
    /// Keyed by zombie id (BTreeMap: the same order every run, so the physics stays deterministic).
    pub(super) bodies: BTreeMap<u64, RagdollBody>,
    /// Joint matrices in world space per zombie id (live or frozen).
    pub(super) poses: BTreeMap<u64, Vec<Mat4>>,
}

impl Default for RagdollSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl RagdollSystem {
    /// Loads `data/ragdoll.json`. A broken file turns ragdolls off (the cheap death stays).
    pub fn new() -> Self {
        let cfg = match RagdollConfig::load() {
            Ok(c) => Some(Arc::new(c)),
            Err(e) => {
                log::warn!("ragdolls off: {e}");
                None
            }
        };
        Self {
            cfg,
            world: RagdollWorld::new(),
            pool: RagdollPool::new(0),
            bodies: BTreeMap::new(),
            poses: BTreeMap::new(),
        }
    }

    /// Ragdolls alive now (physics bodies, not frozen corpses).
    pub fn live(&self) -> usize {
        self.pool.len()
    }

    /// Joint matrices (world space) of zombie `id`'s body, live or frozen.
    pub fn pose(&self, id: u64) -> Option<&Vec<Mat4>> {
        self.poses.get(&id)
    }

    /// How long a dead body stays in the world (data; 12 s if the file is missing).
    pub fn corpse_seconds(&self) -> f32 {
        self.cfg.as_ref().map_or(crate::zombies::types::CORPSE_SECONDS, |c| c.corpse_seconds)
    }

    /// How far a dead body has sunk into the ground (metres) after `dead_for` seconds.
    pub fn sink(&self, dead_for: f32) -> f32 {
        self.cfg
            .as_ref()
            .map_or(0.0, |c| sink_offset(dead_for, c.corpse_seconds, c.sink_seconds, c.sink_depth_m))
    }

    /// Sets the active ragdoll cap for a graphics preset (`low`, `medium`, `high`).
    pub fn set_quality(&mut self, quality: &str) {
        let cap = self.cfg.as_ref().map_or(0, |c| c.cap_for(quality));
        let evicted = self.pool.set_cap(cap);
        for id in evicted {
            self.freeze(id);
        }
    }

    /// Turns a live ragdoll into a corpse: its physics body goes, its last pose stays.
    pub(super) fn freeze(&mut self, id: u64) {
        if let Some(RagdollBody::Active { phys, .. }) = self.bodies.get(&id) {
            let phys = *phys;
            self.world.remove(phys);
            self.bodies.insert(id, RagdollBody::Frozen);
        }
        self.pool.remove(id);
    }
}
