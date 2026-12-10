//! The trap runtime (V10 W5 B3): the placed traps, their drawn models, the flare lights and the
//! `traps` save. Rules live in `game_camp::traps`.

use engine::render::SpotLight;
use game::traps::{TrapConfigData, Traps};
use glam::Vec3;

use crate::props::{Placed, PropLibrary};

/// The trap runtime: the pure trap state plus the loaded numbers, the frame timer and the lights.
#[derive(Default)]
pub struct TrapPlay {
    pub traps: Traps,
    /// Flare lights of this frame (filled by the trap step).
    pub lights: Vec<SpotLight>,
    cfg: Option<TrapConfigData>,
    timer: f32,
}

impl TrapPlay {
    /// The trap numbers, read once from data/traps.json.
    pub fn config(&mut self) -> Option<&TrapConfigData> {
        if self.cfg.is_none() {
            match TrapConfigData::from_repo() {
                Ok(cfg) => self.cfg = Some(cfg),
                Err(e) => {
                    log::warn!("traps: {e}; no traps");
                    return None;
                }
            }
        }
        self.cfg.as_ref()
    }

    /// Counts `dt` and returns the seconds since the last check once `every` is reached.
    pub fn check_delay(&mut self, dt: f32, every: f32) -> Option<f32> {
        self.timer += dt.max(0.0);
        if self.timer < every.max(0.0) {
            return None;
        }
        let elapsed = self.timer;
        self.timer = 0.0;
        Some(elapsed)
    }

    /// Places a trap of `kind` (data) at a spot. False when the kind is unknown.
    pub fn place(&mut self, kind: &str, position: Vec3, yaw: f32) -> bool {
        let Some(cfg) = self.config().cloned() else {
            return false;
        };
        self.traps.place(kind, &cfg, position, yaw).is_some()
    }

    /// Removes the trap nearest `at` and returns the item to refund (empty when it was worn out).
    pub fn remove_nearest(&mut self, at: Vec3) -> Option<String> {
        let cfg = self.config().cloned()?;
        let trap = self.traps.remove_nearest(at, cfg.remove_range_m)?;
        if trap.uses_left == 0 {
            return Some(String::new());
        }
        Some(
            cfg.kinds
                .get(&trap.kind)
                .map(|d| d.item.clone())
                .unwrap_or_default(),
        )
    }

    /// The save value stored under `traps`.
    pub fn to_save(&self) -> serde_json::Value {
        self.traps.to_save()
    }

    /// Restores the placed traps from a save.
    pub fn load_from_save(&mut self, value: &serde_json::Value) {
        self.traps.load_save(value);
    }

    /// Reloads turrets within reach of the player from the bag.
    pub fn reload_near(&mut self, at: Vec3, inventory: &mut game::Inventory) {
        let Some(cfg) = self.config().cloned() else {
            return;
        };
        for trap in &mut self.traps.list {
            let Some(def) = cfg.kinds.get(&trap.kind) else {
                continue;
            };
            if def.max_ammo == 0
                || trap.ammo >= def.max_ammo
                || trap.position.distance(at) > cfg.interact_range_m
            {
                continue;
            }
            let want = def.max_ammo - trap.ammo;
            let have = inventory.count(&def.ammo_item).min(want);
            if have > 0 && inventory.remove(&def.ammo_item, have) {
                trap.ammo += have;
            }
        }
    }

    /// The drawn traps this frame (spent ones are already gone from the list).
    pub fn placed(
        &self,
        device: &wgpu::Device,
        pack: &pack::ModelPack,
        library: &mut PropLibrary,
    ) -> Vec<Placed> {
        let Some(cfg) = &self.cfg else {
            return Vec::new();
        };
        let mut out = Vec::new();
        for trap in &self.traps.list {
            let Some(def) = cfg.kinds.get(&trap.kind) else {
                continue;
            };
            let Some(slot) = library.get(device, pack, &def.model, false) else {
                continue;
            };
            out.push(library.place(slot, trap.position, trap.yaw, 1.0));
        }
        out
    }
}
