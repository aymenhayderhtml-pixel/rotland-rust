//! The town reclaim runtime (V10 N6): the reclaim state, the town circles from the world seed,
//! the kills counted this frame and the map marker of each overrun or freed town. Rules live in
//! `game_camp::reclaim`.

use std::collections::HashMap;

use game::reclaim::{ReclaimConfig, ReclaimState};
use glam::Vec2;
use world::WorldGenerator;

/// One town circle in the drawn world. `id` is the living-world town id.
pub struct TownCircle {
    pub id: String,
    pub name: String,
    pub center: Vec2,
    pub radius: f32,
}

/// The reclaim runtime. Saved under `reclaim` (see `save_load.rs`).
#[derive(Default)]
pub struct ReclaimPlay {
    pub(super) state: ReclaimState,
    pub(super) cfg: Option<ReclaimConfig>,
    pub(super) towns: Vec<TownCircle>,
    pub(super) built: bool,
    /// Zombie kills since the last step (filled by the kill progress code).
    pub(super) pending_kills: u32,
    /// Map pin id and colour of each town's marker.
    pub(super) marks: HashMap<String, (u64, game::PinColor)>,
}

impl ReclaimPlay {
    /// Reads the numbers and the town circles once from the world seed.
    pub fn ensure_built(&mut self, world_gen: &WorldGenerator) {
        if self.built {
            return;
        }
        self.built = true;
        match ReclaimConfig::from_repo() {
            Ok(cfg) => self.cfg = Some(cfg),
            Err(e) => log::warn!("reclaim: {e}; towns cannot be freed"),
        }
        self.towns = world_gen
            .towns()
            .iter()
            .map(|t| TownCircle {
                id: t.key.clone(),
                name: t.name.clone(),
                center: t.center,
                radius: t.radius,
            })
            .collect();
    }

    /// The reclaim numbers, once loaded.
    pub fn cfg(&self) -> Option<&ReclaimConfig> {
        self.cfg.as_ref()
    }

    /// Towns freed so far (V10 P3 endings).
    pub fn towns_reclaimed(&self) -> u32 {
        self.towns.iter().filter(|t| self.state.is_reclaimed(&t.id)).count() as u32
    }

    /// Counts one zombie kill for the next step.
    pub fn note_kill(&mut self) {
        self.pending_kills = self.pending_kills.saturating_add(1);
    }

    /// Takes the kills counted since the last step.
    pub fn take_kills(&mut self) -> u32 {
        std::mem::take(&mut self.pending_kills)
    }

    /// The save value stored under `reclaim`.
    pub fn to_save(&self) -> serde_json::Value {
        self.state.to_save()
    }

    /// Restores the saved reclaim state.
    pub fn load_from_save(&mut self, value: &serde_json::Value) {
        self.state.load_save(value);
    }
}
