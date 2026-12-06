//! R87 per-frame gore step: wound marks age, flying limb pieces move, and the state of removed
//! zombies (their marks and pieces) is dropped. Runs after the corpse cap.

use std::collections::HashSet;

use game::gore::LooseParams;

use super::gore_state::GoreEvent;
use super::Zombies;

impl Zombies {
    pub(super) fn gore_frame(&mut self, dt: f32) {
        let cfg = self.gore.cfg.clone();
        let alive: HashSet<u64> = self.list.iter().map(|z| z.id).collect();
        if !self.gore.per.is_empty() {
            self.gore.per.retain(|id, _| alive.contains(id));
        }
        if dt > 0.0 {
            for g in self.gore.per.values_mut() {
                g.wounds.tick(dt);
            }
            let params = LooseParams {
                gravity: cfg.loose_gravity_ms2,
                friction_per_sec: cfg.loose_friction_per_sec,
                life_sec: cfg.loose_limb_sec,
            };
            self.gore.loose.step(dt, params);
        }
        self.gore.loose.retain(cfg.loose_limb_sec, &|id| alive.contains(&id));
    }

    /// Drains the blood-puff events of limbs that came off since the last call.
    pub fn take_gore_events(&mut self) -> Vec<GoreEvent> {
        self.gore.take_events()
    }
}
