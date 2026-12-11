//! Boss zombies at runtime (V10 Z4). The numbers and rules are in `game_zombie::bosses`; this
//! file spawns the boss zombie, feeds it hits and ticks, and remembers which bosses are dead.
//! Spawn hooks at each place and the HUD bar call into this runtime.

use std::collections::{BTreeSet, HashMap};

use game::bosses::{BossAction, BossConfig, BossState, HitOutcome};
use glam::Vec3;

use crate::zombies::Zombies;

/// Extra-systems save key for the list of killed boss ids (`systems.extra`).
pub const SAVE_KEY: &str = "bosses"; // new: DECISIONS 2026-12-10 (bosses save)

/// Live boss runtime: one state per boss, the zombie id each boss is drawn as, and killed ids.
pub struct BossRuntime {
    cfg: BossConfig,
    states: HashMap<String, BossState>,
    /// boss id -> zombie id while the boss is spawned.
    zombie_ids: HashMap<String, u64>,
    /// Boss ids that are dead for good (saved).
    killed: BTreeSet<String>,
}

impl BossRuntime {
    /// Builds the runtime from the config and the saved killed ids. Killed bosses never spawn.
    pub fn new(cfg: BossConfig, killed: &[String]) -> Self {
        let states = cfg.bosses.iter().map(|d| (d.id.clone(), BossState::new(d))).collect();
        let killed: BTreeSet<String> = killed
            .iter()
            .filter(|id| cfg.by_id(id).is_some())
            .cloned()
            .collect();
        Self { cfg, states, zombie_ids: HashMap::new(), killed }
    }

    /// Killed boss ids, for the save.
    pub fn killed_list(&self) -> Vec<String> {
        self.killed.iter().cloned().collect()
    }

    pub fn is_killed(&self, boss_id: &str) -> bool {
        self.killed.contains(boss_id)
    }

    /// The live state of a boss, if it exists.
    pub fn state(&self, boss_id: &str) -> Option<&BossState> {
        self.states.get(boss_id)
    }

    /// Spawns the boss of `place` at `at` as a zombie of its base kind. Returns the zombie id, or
    /// None when the place has no boss, the boss is already dead, or it is already out.
    pub fn spawn(&mut self, z: &mut Zombies, place: &str, at: Vec3) -> Option<u64> {
        let def = self.cfg.for_place(place)?.clone();
        if self.killed.contains(&def.id) || self.zombie_ids.contains_key(&def.id) {
            return None;
        }
        let zid = z.spawn_kind(&def.base_kind, at)?;
        self.zombie_ids.insert(def.id, zid);
        Some(zid)
    }

    /// Which boss, if any, a zombie id belongs to.
    pub fn boss_of_zombie(&self, zombie_id: u64) -> Option<&str> {
        self.zombie_ids
            .iter()
            .find(|(_, zid)| **zid == zombie_id)
            .map(|(bid, _)| bid.as_str())
    }

    /// Applies one hit to the boss that zombie id belongs to. None when it is not a boss.
    pub fn hit(
        &mut self,
        zombie_id: u64,
        amount: f32,
        from_back: bool,
        ap: bool,
    ) -> Option<HitOutcome> {
        let bid = self.boss_of_zombie(zombie_id)?.to_string();
        let def = self.cfg.by_id(&bid)?.clone();
        let state = self.states.get_mut(&bid)?;
        Some(state.apply_hit(&def, amount, from_back, ap))
    }

    /// Advances every spawned boss. `dist_to_player` gives the planar distance of a boss id from
    /// the player. Returns the actions with the boss id they belong to.
    pub fn tick(
        &mut self,
        dt: f32,
        dist_to_player: impl Fn(&str) -> f32,
    ) -> Vec<(String, BossAction)> {
        let mut out = Vec::new();
        for bid in self.zombie_ids.keys() {
            let Some(def) = self.cfg.by_id(bid) else { continue };
            let Some(state) = self.states.get_mut(bid) else { continue };
            for act in state.tick(def, dt, dist_to_player(bid)) {
                out.push((bid.clone(), act));
            }
        }
        out
    }

    /// Clears spawned bosses whose zombie is gone. A boss that died (health 0) is marked killed.
    /// Call once per frame after the zombies step.
    pub fn reconcile(&mut self, z: &Zombies) {
        let mut gone: Vec<String> = Vec::new();
        for (bid, zid) in &self.zombie_ids {
            let alive = z.list.iter().any(|q| q.id == *zid && !q.health.is_dead());
            if !alive {
                gone.push(bid.clone());
            }
        }
        for bid in gone {
            self.zombie_ids.remove(&bid);
            if self.states.get(&bid).is_some_and(|s| s.is_dead()) {
                self.killed.insert(bid);
            }
        }
    }

    /// The HUD health bar for the boss of `place` while it is spawned: (name, health 0..=1).
    pub fn hud_bar(&self, place: &str) -> Option<(&str, f32)> {
        let def = self.cfg.for_place(place)?;
        if !self.zombie_ids.contains_key(&def.id) {
            return None;
        }
        let state = self.states.get(&def.id)?;
        Some((def.name.as_str(), state.health_frac()))
    }
}
