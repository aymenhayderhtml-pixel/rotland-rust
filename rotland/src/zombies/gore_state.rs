//! R87 gore state for the live zombies: wound marks and lost limbs per zombie, the flying limb
//! pieces, and the events the app turns into blood puffs. Rules: `game::gore`; hooks: `gore_hit.rs`,
//! `gore_pose.rs`, `gore_frame.rs`; drawing: `crate::gore_view`.

use std::collections::HashMap;
use std::sync::Arc;

use game::gore::{GoreConfig, LimbState, LooseLimbs, WoundList};
use glam::{Mat4, Vec3};

/// The wound marks and lost limbs of one zombie.
#[derive(Default)]
pub struct ZombieGore {
    pub wounds: WoundList,
    pub limbs: LimbState,
}

/// A limb came off at `pos` (a blood puff). `dir` is the way the hit came from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GoreEvent {
    pub pos: Vec3,
    pub dir: Vec3,
}

/// World matrices for this frame's gore drawing, filled by the zombie pose.
#[derive(Default)]
pub struct GoreDraws {
    pub fresh: Vec<Mat4>,
    pub dried: Vec<Mat4>,
    pub stumps: Vec<Mat4>,
    pub loose: Vec<Mat4>,
    /// V10 Z1: acid puddles left by spitters (flat ground discs).
    pub acid: Vec<Mat4>,
}

pub struct GoreState {
    /// data/gore.json, shared. Panics at start if the file is broken (like the other data files).
    pub cfg: Arc<GoreConfig>,
    /// Gore Normal: true (limbs come off). Gore Low: false (marks only).
    pub limb_loss: bool,
    pub per: HashMap<u64, ZombieGore>,
    pub loose: LooseLimbs,
    pub events: Vec<GoreEvent>,
}

impl GoreState {
    pub fn load() -> Self {
        let cfg = GoreConfig::load().unwrap_or_else(|e| panic!("failed to load data/gore.json: {e}"));
        let loose = LooseLimbs::new(cfg.max_loose_limbs);
        Self { cfg: Arc::new(cfg), limb_loss: true, per: HashMap::new(), loose, events: Vec::new() }
    }

    /// True when zombie `id` has lost a limb that is not lethal (an arm): it bites weaker.
    pub fn armless(&self, id: u64) -> bool {
        self.per.get(&id).is_some_and(|g| g.limbs.any_lost_non_lethal(&self.cfg))
    }

    /// The events since the last call (oldest first).
    pub fn take_events(&mut self) -> Vec<GoreEvent> {
        std::mem::take(&mut self.events)
    }
}
