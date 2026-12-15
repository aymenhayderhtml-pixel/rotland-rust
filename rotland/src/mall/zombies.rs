//! Mall zombie runtime (V10 W6 W4D), the hospital's pattern: while the player is inside the mall,
//! the spawn points of the rooms within `visibleHops` graph hops are woken through the normal
//! zombie system (same models, pooling, chase/attack as the mine/subway/POI zombies). Leaving the
//! mall despawns them; killed points stay dead until `respawnDays` pass.

use std::collections::HashMap;

use glam::Vec3;
use physics::PhysicsWorld;
use world::mall::{self as world_mall, MallConfig, MallSite, SpawnPoint};

use crate::zombies::Zombies;

/// The mall's zombie runtime: spawn points, the live point->zombie map and killed days.
pub struct MallZombieRuntime {
    points: Vec<SpawnPoint>,
    kind: String,
    max_awake: u32,
    respawn_days: u32,
    /// point id -> zombie id currently spawned and tracked.
    spawned: HashMap<String, u64>,
    /// point id -> game day it was killed; the point stays dead until respawn days pass.
    dead: HashMap<String, u32>,
}

impl MallZombieRuntime {
    /// Builds the runtime from `data/mall.json`: its spawn points and zombie numbers.
    pub fn new(cfg: &MallConfig, seed: i32) -> Self {
        Self {
            points: world_mall::spawn_points(cfg, seed),
            kind: cfg.zombies.kind.clone(),
            max_awake: cfg.zombies.max_awake,
            respawn_days: cfg.zombies.respawn_days,
            spawned: HashMap::new(),
            dead: HashMap::new(),
        }
    }

    /// Spawn points (for tests and checks).
    pub fn points(&self) -> &[SpawnPoint] {
        &self.points
    }

    /// Per-frame update while the mall exists.
    #[allow(clippy::too_many_arguments)]
    pub fn tick(
        &mut self,
        z: &mut Zombies,
        physics: &PhysicsWorld,
        site: &MallSite,
        max_hops: usize,
        inside: bool,
        hops: &[usize],
        day: u32,
        player: Vec3,
        play: &mut crate::app::state::PlaySide,
    ) {
        if !inside {
            self.despawn_all(z);
            return;
        }
        self.clear_respawned(day);
        self.reconcile_deaths(z, day);
        self.activate(z, physics, site, max_hops, hops, player, play);
    }

    /// Despawns every currently spawned mall zombie (used when the player leaves).
    fn despawn_all(&mut self, z: &mut Zombies) {
        if self.spawned.is_empty() {
            return;
        }
        let ids: Vec<u64> = self.spawned.values().copied().collect();
        z.despawn(&ids);
        self.spawned.clear();
    }

    /// Drops dead entries whose respawn days have passed so their points can spawn again.
    fn clear_respawned(&mut self, day: u32) {
        let respawn_days = self.respawn_days; // data: mall.json zombies.respawnDays
        self.dead
            .retain(|_id, dead_day| day.saturating_sub(*dead_day) < respawn_days);
    }

    /// Moves spawned zombies that died (or vanished) into the dead map and frees their point.
    fn reconcile_deaths(&mut self, z: &Zombies, day: u32) {
        let mut died: Vec<String> = Vec::new();
        for (pid, zid) in &self.spawned {
            let gone = z
                .list
                .iter()
                .find(|q| q.id == *zid)
                .is_none_or(|q| q.health.is_dead());
            if gone {
                died.push(pid.clone());
            }
        }
        for pid in died {
            self.spawned.remove(&pid);
            self.dead.insert(pid, day);
        }
    }

    /// Wakes the nearest unoccupied, non-dead points within `max_hops`, up to `max_awake`.
    #[allow(clippy::too_many_arguments)]
    fn activate(
        &mut self,
        z: &mut Zombies,
        physics: &PhysicsWorld,
        site: &MallSite,
        max_hops: usize,
        hops: &[usize],
        player: Vec3,
        play: &mut crate::app::state::PlaySide,
    ) {
        let mut candidates: Vec<&SpawnPoint> = self
            .points
            .iter()
            .filter(|p| {
                let in_hops = hops.get(p.part).is_some_and(|&h| h <= max_hops);
                let free = !self.spawned.contains_key(&p.id) && !self.dead.contains_key(&p.id);
                in_hops && free
            })
            .collect();
        candidates.sort_by(|a, b| {
            let wa = site.to_world(a.local).distance_squared(player);
            let wb = site.to_world(b.local).distance_squared(player);
            wa.total_cmp(&wb)
        });
        let mut awake = self.spawned.len();
        for p in candidates {
            if awake >= self.max_awake as usize {
                break;
            }
            let world_pos = site.to_world(p.local);
            // Stand on the room floor: raycast down through the mall colliders, from a bit above
            // the floor point so the ray does not start on the surface.
            let from = world_pos + Vec3::Y * 1.5;
            let Some(floor_y) = physics
                .raycast(from, Vec3::NEG_Y, 14.5)
                .map(|hit| hit.point.y)
            else {
                continue;
            };
            let at = Vec3::new(world_pos.x, floor_y, world_pos.z);
            if let Some(zid) = crate::rot_adapt_play::spawn_adapted(&mut play.rot_adapt, &play.region_play, z, &self.kind, at, None) {
                z.set_always_step(zid);
                self.spawned.insert(p.id.clone(), zid);
                awake += 1;
            }
        }
    }

    /// Serializes the dead map as `{ "dead": { "<point id>": <day killed> } }`.
    pub fn to_save(&self) -> serde_json::Value {
        let mut map = serde_json::Map::new();
        let mut sorted: Vec<(&String, &u32)> = self.dead.iter().collect();
        sorted.sort_by(|a, b| a.0.cmp(b.0));
        for (id, day) in sorted {
            map.insert(id.clone(), serde_json::json!(day));
        }
        serde_json::json!({ "dead": serde_json::Value::Object(map) })
    }
}

/// Per-frame hook called from the zombie step: wakes/despawns the mall's zombies with inside mode.
pub fn step(
    z: &mut Zombies,
    world: &mut crate::app::state::WorldState,
    play: &mut crate::app::state::PlaySide,
    player: Vec3,
) {
    let day = play.clock.day.max(0) as u32;
    // Disjoint field borrows: physics is one field of the world, the mall runtime another.
    let physics = &world.physics;
    if let Some(mall) = world.mall.as_mut() {
        mall.tick_zombies(z, physics, day, player, play);
    }
}
