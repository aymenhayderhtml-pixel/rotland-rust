//! Boss zombies at runtime (V10 Z4). The numbers and rules are in `game_zombie::bosses`; this
//! file spawns the boss zombie, syncs its health into the boss state, and remembers dead bosses.
//! The per-frame hook is in `step.rs`, the HUD bar in `draw.rs`.

pub mod abilities;
pub mod draw;
pub mod step;

use std::collections::{BTreeSet, HashMap};

use self::abilities::Running;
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
    /// The charge or burrow a boss is playing out right now.
    running: HashMap<String, Running>,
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

/// Builds the runtime from a saved `bosses` value: the killed ids and each boss's damaged health.
/// The old save format (a plain id array) still loads.
pub fn build_from_save(value: &serde_json::Value) -> Option<BossRuntime> {
    let (killed, health) = parse_save(value);
    let mut runtime = build(&killed)?;
    runtime.restore_health(&health);
    Some(runtime)
}

/// Reads a saved `bosses` value. The old format is a plain id array; the new one is
/// `{"killed": [ids], "health": {boss id: hp}}`.
pub fn parse_save(value: &serde_json::Value) -> (Vec<String>, HashMap<String, f32>) {
    if let Some(ids) = value.as_array() {
        let killed = ids.iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
        return (killed, HashMap::new());
    }
    let killed: Vec<String> = value
        .get("killed")
        .and_then(|v| v.as_array())
        .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
        .unwrap_or_default();
    let health: HashMap<String, f32> = value
        .get("health")
        .and_then(|v| v.as_object())
        .map(|o| {
            o.iter()
                .filter_map(|(id, hp)| hp.as_f64().map(|h| (id.clone(), h as f32)))
                .collect()
        })
        .unwrap_or_default();
    (killed, health)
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
        Self { cfg, states, zombie_ids: HashMap::new(), killed, running: HashMap::new() }
    }

    /// Killed boss ids, for the save.
    pub fn killed_list(&self) -> Vec<String> {
        self.killed.iter().cloned().collect()
    }

    /// The `bosses` save value: killed ids and each boss's current health.
    pub fn to_save(&self) -> serde_json::Value {
        let health: serde_json::Map<String, serde_json::Value> = self
            .states
            .iter()
            .map(|(id, s)| (id.clone(), serde_json::json!(s.health())))
            .collect();
        serde_json::json!({ "killed": self.killed_list(), "health": health })
    }

    /// Restores each non-killed boss's saved health (clamped; unknown ids are ignored).
    pub fn restore_health(&mut self, health: &HashMap<String, f32>) {
        for (id, hp) in health {
            if self.killed.contains(id) {
                continue;
            }
            let Some(def) = self.cfg.by_id(id) else { continue };
            if let Some(state) = self.states.get_mut(id) {
                state.restore_health(def, *hp);
            }
        }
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
        // V10 RA: the boss draws as its base kind's model, scaled up and tinted (the look is
        // built in `zombies::Zombies::new` from data/bosses.json).
        let look = format!("boss_{}", def.id);
        let zid = z.spawn_kind_look(&def.base_kind, at, Some(look.as_str()))?;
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
            self.running.remove(&def.id);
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
            self.running.remove(&bid);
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

    /// v3 W4-LORDS: spawns a named Horde Lord as a brute boss at `at`, scaled by `strength`
    /// (1.0 = base). It reuses the brute boss def (look, phases, charge) and shows the lord's
    /// name on the boss bar. Returns the zombie id while the lord is out.
    pub fn spawn_lord(&mut self, z: &mut Zombies, name: &str, strength: f32, at: Vec3) -> Option<u64> {
        let strength = if strength.is_finite() { strength.clamp(0.5, 4.0) } else { 1.0 };
        let id = format!("lord:{name}");
        // The stadium brute is the brute-based boss def from data/bosses.json; its look is
        // loaded by `zombies::Zombies::new` (boss_<id>) and reused for every lord.
        let template = self
            .cfg
            .bosses
            .iter()
            .find(|b| b.id == "stadium_brute")
            .or_else(|| self.cfg.bosses.iter().find(|b| b.base_kind == "brute"))?
            .clone();
        let look = format!("boss_{}", template.id);
        let mut def = template;
        def.id = id.clone();
        def.place = "lord".to_string();
        def.name = name.to_string();
        def.base_kind = "brute".to_string();
        def.scale *= strength;
        def.max_health = (def.max_health * strength).max(1.0);
        // A lord drops no unique item and unlocks no journal note.
        def.unique_item.clear();
        def.journal_id.clear();
        for phase in &mut def.phases {
            phase.damage_mult *= strength;
        }
        match self.cfg.bosses.iter_mut().find(|b| b.id == id) {
            Some(slot) => *slot = def.clone(),
            None => self.cfg.bosses.push(def.clone()),
        }
        let zid = z.spawn_kind_look(&def.base_kind, at, Some(look.as_str()))?;
        let state = BossState::new(&def);
        let health = state.health();
        self.states.insert(id.clone(), state);
        if let Some(zb) = z.list.iter_mut().find(|q| q.id == zid) {
            zb.health = Health::new(def.max_health);
            zb.health.set_current(health);
        }
        z.boss_armor.insert(zid, def.armor.clone());
        z.set_always_step(zid);
        self.killed.remove(&id);
        self.zombie_ids.insert(id, zid);
        Some(zid)
    }

    /// v3 W4-LORDS: removes a spawned lord boss from the world (the player left its territory).
    pub fn despawn_lord(&mut self, z: &mut Zombies, name: &str) {
        let id = format!("lord:{name}");
        if let Some(zid) = self.zombie_ids.remove(&id) {
            z.despawn(&[zid]);
            z.boss_armor.remove(&zid);
            self.running.remove(&id);
        }
    }

    /// v3 W4-LORDS: true while the named lord boss is out in the world.
    pub fn lord_alive(&self, name: &str) -> bool {
        let id = format!("lord:{name}");
        self.zombie_ids.contains_key(&id)
            && !self.states.get(&id).is_some_and(|s| s.is_dead())
    }

    /// v3 W4-LORDS: true when the named lord boss was spawned and its health reached 0.
    pub fn lord_slain(&self, name: &str) -> bool {
        let id = format!("lord:{name}");
        self.states.get(&id).is_some_and(|s| s.is_dead())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runtime() -> BossRuntime {
        build(&[]).expect("data/bosses.json loads")
    }

    #[test]
    fn damaged_boss_health_round_trips_through_the_save() {
        let mut rt = runtime();
        let def = rt.cfg.bosses[0].clone();
        let state = rt.states.get_mut(&def.id).expect("boss state");
        state.restore_health(&def, def.max_health * 0.4);
        let saved = rt.to_save();
        let back = build_from_save(&saved).expect("save loads");
        let hp = back.states[&def.id].health();
        assert!((hp - def.max_health * 0.4).abs() < 0.01, "damaged health kept: {hp}");
        assert!(back.killed_list().is_empty());
    }

    #[test]
    fn an_old_plain_id_array_save_still_loads_killed() {
        let def = runtime().cfg.bosses[0].clone();
        let old = serde_json::json!([def.id.clone()]);
        let back = build_from_save(&old).expect("old save loads");
        assert_eq!(back.killed_list(), vec![def.id]);
    }

    #[test]
    fn killed_ids_and_health_are_both_saved() {
        let mut rt = runtime();
        let def = rt.cfg.bosses[0].clone();
        rt.killed.insert(def.id.clone());
        let (killed, health) = parse_save(&rt.to_save());
        assert_eq!(killed, vec![def.id.clone()]);
        assert!(health.contains_key(&def.id));
    }
}
