//! Boss zombies at runtime (V10 Z4). The numbers and rules are in `game_zombie::bosses`; this
//! file spawns the boss zombie, syncs its health into the boss state, and remembers dead bosses.
//! The per-frame hook is in `step.rs`, the HUD bar in `draw.rs`.

pub mod draw;
pub mod step;

use std::collections::{BTreeSet, HashMap};

use game::bosses::{BossConfig, BossDef, BossState};
use game::Health;
use glam::Vec3;

use crate::zombies::Zombies;

/// Extra-systems save key for the list of killed boss ids (`systems.extra`).
pub const SAVE_KEY: &str = "bosses"; // new: DECISIONS 2026-12-10 (bosses save)

/// The HUD bar shows a boss only this close (metres). Job spec V10 QA.
pub const HUD_RANGE_M: f32 = 40.0;

/// Live boss runtime: one state per boss, the zombie id each boss is drawn as, and killed ids.
pub struct BossRuntime {
    cfg: BossConfig,
    states: HashMap<String, BossState>,
    /// boss id -> zombie id while the boss is spawned.
    zombie_ids: HashMap<String, u64>,
    /// Boss ids that are dead for good (saved).
    killed: BTreeSet<String>,
}

/// A boss that died this frame: its id and where its zombie fell.
pub type BossDeath = (String, Vec3);

/// Loads the boss config and builds the runtime with the saved killed ids. None when the data
/// file is bad (the game then runs without bosses).
pub fn build(killed: &[String]) -> Option<BossRuntime> {
    match BossConfig::load_default() {
        Ok(cfg) => Some(BossRuntime::new(cfg, killed)),
        Err(e) => {
            log::warn!("bosses: {e}; no boss zombies");
            None
        }
    }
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

    /// The data of a boss (unique item, journal id, name).
    pub fn def(&self, boss_id: &str) -> Option<&BossDef> {
        self.cfg.by_id(boss_id)
    }

    /// Spawns the boss of `place` at `at` as a zombie of its base kind, with the boss health and
    /// armor. Returns the zombie id, or None when the place has no boss, the boss is dead, or it
    /// is already out.
    pub fn spawn(&mut self, z: &mut Zombies, place: &str, at: Vec3) -> Option<u64> {
        let def = self.cfg.for_place(place)?;
        if self.killed.contains(&def.id) || self.zombie_ids.contains_key(&def.id) {
            return None;
        }
        let zid = z.spawn_kind(&def.base_kind, at)?;
        // The zombie body carries the boss health; a boss that left the place keeps its health.
        let health = self.states.get(&def.id).map_or(def.max_health, BossState::health);
        if let Some(zb) = z.list.iter_mut().find(|q| q.id == zid) {
            zb.health = Health::new(def.max_health);
            zb.health.set_current(health);
        }
        z.boss_armor.insert(zid, def.armor.clone());
        z.set_always_step(zid);
        self.zombie_ids.insert(def.id.clone(), zid);
        Some(zid)
    }

    /// Removes the boss of `place` from the world (the player left). Its health is kept.
    pub fn despawn_place(&mut self, z: &mut Zombies, place: &str) {
        let Some(def) = self.cfg.for_place(place) else { return };
        if let Some(zid) = self.zombie_ids.remove(&def.id) {
            z.despawn(&[zid]);
            z.boss_armor.remove(&zid);
        }
    }

    /// Syncs each spawned boss with its zombie's health, forgets bosses whose zombie is gone and
    /// marks dead bosses killed. Returns the bosses that died this call. Call once per frame after
    /// the zombies step.
    pub fn reconcile(&mut self, z: &mut Zombies) -> Vec<BossDeath> {
        let mut deaths = Vec::new();
        let mut gone: Vec<String> = Vec::new();
        for (bid, zid) in &self.zombie_ids {
            let Some(zb) = z.list.iter().find(|q| q.id == *zid) else {
                gone.push(bid.clone());
                continue;
            };
            let (Some(def), Some(state)) = (self.cfg.by_id(bid), self.states.get_mut(bid)) else {
                continue;
            };
            let dead_body = zb.health.is_dead();
            state.sync_health(def, if dead_body { 0.0 } else { zb.health.current() });
            if state.is_dead() {
                deaths.push((bid.clone(), zb.position));
                gone.push(bid.clone());
            }
        }
        for bid in gone {
            if let Some(zid) = self.zombie_ids.remove(&bid) {
                z.boss_armor.remove(&zid);
            }
            if self.states.get(&bid).is_some_and(|s| s.is_dead()) {
                self.killed.insert(bid);
            }
        }
        deaths
    }

    /// The HUD health bar for the boss of `place`: (name, health 0..=1), only while the boss is
    /// spawned and within `HUD_RANGE_M` of the player.
    pub fn hud_bar(&self, z: &Zombies, place: &str, player: Vec3) -> Option<(&str, f32)> {
        let def = self.cfg.for_place(place)?;
        let zid = *self.zombie_ids.get(&def.id)?;
        let zb = z.list.iter().find(|q| q.id == zid)?;
        if zb.position.distance(player) > HUD_RANGE_M {
            return None;
        }
        let state = self.states.get(&def.id)?;
        Some((def.name.as_str(), state.health_frac()))
    }
}
