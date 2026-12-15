//! Bunker zombie runtime (V10 W4B).
//!
//! While the player is inside the bunker, the spawn points of the spaces within `visibleHops`
//! graph hops are woken through the normal zombie system (same models, pooling, chase/attack as the
//! mine/subway/POI zombies). Leaving the bunker despawns them; killed points stay dead until
//! `respawnDays` pass and the dead map is saved under the `bunker_zombies` extra-systems key.

use std::collections::HashMap;

use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::bunker::{BunkerLayout, BunkerSite};
use world::WorldGenerator;

use crate::app::state::{PlaySide, WorldState};
use crate::bunker::BunkerWorld;
use crate::zombies::Zombies;

/// Extra-systems save id for the bunker zombie dead map.
pub const BUNKER_ZOMBIES_SAVE_ID: &str = "bunker_zombies";

/// One spawn point in world terms: stable id, layout part, place and zombie kind.
#[derive(Clone, Debug, PartialEq)]
pub struct BunkerSpawnPoint {
    pub id: String,
    pub part: usize,
    pub local: Vec3,
    pub kind: String,
}

/// The bunker's zombie runtime: spawn points, the live point->zombie map and killed days.
pub struct BunkerZombieRuntime {
    points: Vec<BunkerSpawnPoint>,
    max_awake: u32,
    respawn_days: u32,
    site: BunkerSite,
    /// point id -> zombie id currently spawned and tracked.
    spawned: HashMap<String, u64>,
    /// point id -> game day it was killed; the point stays dead until respawn days pass.
    dead: HashMap<String, u32>,
}

impl BunkerZombieRuntime {
    /// Per-frame update while a bunker exists.
    fn tick(
        &mut self,
        z: &mut Zombies,
        physics: &PhysicsWorld,
        bunker: &BunkerWorld,
        play: &mut PlaySide,
        player: Vec3,
    ) {
        let day = play.clock.day.max(0) as u32;
        let (inside, hops) = bunker.zombie_graph(player);
        if !inside {
            self.despawn_all(z);
            return;
        }
        self.clear_respawned(day);
        self.reconcile_deaths(z, day);
        self.activate(z, physics, bunker, &hops, player, play);
    }

    /// Despawns every currently spawned bunker zombie (used when the player leaves).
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
        let respawn_days = self.respawn_days;
        self.dead.retain(|_id, dead_day| day.saturating_sub(*dead_day) < respawn_days);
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

    /// Wakes the nearest unoccupied, non-dead points within `visibleHops`, up to `maxAwake`.
    fn activate(
        &mut self,
        z: &mut Zombies,
        physics: &PhysicsWorld,
        bunker: &BunkerWorld,
        hops: &[usize],
        player: Vec3,
        play: &mut PlaySide,
    ) {
        let max_hops = bunker.inside().def.draw.visible_hops;
        let max_awake = self.max_awake as usize;
        let mut candidates: Vec<(f32, &BunkerSpawnPoint)> = self
            .points
            .iter()
            .filter(|p| {
                let in_hops = hops.get(p.part).is_some_and(|&h| h <= max_hops);
                let free = !self.spawned.contains_key(&p.id) && !self.dead.contains_key(&p.id);
                in_hops && free
            })
            .map(|p| (self.site.to_world(p.local).distance_squared(player), p))
            .collect();
        // Nearest first, so the awake cap is spent on zombies around the player.
        candidates.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut awake = self.spawned.len();
        for (_, p) in candidates {
            if awake >= max_awake {
                break;
            }
            let world_pos = bunker.local_to_world(p.local);
            let Some(floor_y) = bunker.floor_under(physics, world_pos) else {
                continue;
            };
            let at = Vec3::new(world_pos.x, floor_y, world_pos.z);
            if let Some(zid) = crate::rot_adapt_play::spawn_adapted(&mut play.rot_adapt, &play.region_play, z, &p.kind, at, None) {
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

    /// Restores the dead map from [`Self::to_save`]. Missing or malformed entries are skipped.
    pub fn load_save(&mut self, value: &serde_json::Value) {
        self.dead.clear();
        let Some(map) = value.get("dead").and_then(|d| d.as_object()) else {
            return;
        };
        for (id, day) in map {
            if let Some(day) = day.as_u64() {
                self.dead.insert(id.clone(), day as u32);
            }
        }
    }
}

/// The start spots in bunker-local ground metres (x, z): the hall middle and the entry spot outside.
pub(crate) fn start_spots(layout: &BunkerLayout, game: &crate::bunker::BunkerGame) -> Vec<Vec2> {
    let mut out = vec![Vec2::new(0.0, -game.entrance_spot_m)];
    if let Some(i) = layout.space_index(&game.hall_space) {
        let c = layout.spaces()[i].centre();
        out.push(Vec2::new(c.x, c.z));
    }
    out
}

/// True when `local` is at least `min` metres (ground, x/z) from every start spot.
pub(crate) fn far_from_starts(local: Vec3, starts: &[Vec2], min: f32) -> bool {
    starts.iter().all(|s| Vec2::new(local.x - s.x, local.z - s.y).length() >= min)
}

/// Builds the runtime for a world generator. None when the world has no bunker or its data is bad.
pub fn build(world_gen: &WorldGenerator) -> Option<BunkerZombieRuntime> {
    let placement = world_gen.bunker_placement()?;
    let layout = BunkerLayout::new(&placement.cfg);
    let z = &placement.cfg.zombies;
    let starts = crate::bunker::BunkerGame::load().map(|g| start_spots(&layout, &g)).unwrap_or_default();
    let mut points = Vec::new();
    for p in &z.points {
        let Some(part) = layout.space_index(&p.space) else {
            continue;
        };
        let local = Vec3::from_array(p.at);
        // data: bunker.json zombies.minStartDistM
        if !far_from_starts(local, &starts, z.min_start_dist_m) {
            continue;
        }
        points.push(BunkerSpawnPoint {
            id: p.id.clone(),
            part,
            local,
            kind: p.kind.clone().unwrap_or_else(|| z.default_kind.clone()),
        });
    }
    Some(BunkerZombieRuntime {
        points,
        max_awake: z.max_awake,
        respawn_days: z.respawn_days,
        site: placement.site,
        spawned: HashMap::new(),
        dead: HashMap::new(),
    })
}

/// Per-frame hook called from the POI/subway zombie step. Lazily builds the runtime on first use.
pub fn step(z: &mut Zombies, world: &mut WorldState, play: &mut PlaySide, player: Vec3) {
    let Some(bunker) = world.bunker.as_ref() else {
        return;
    };
    if world.bunker_zombies.is_none() {
        world.bunker_zombies = world.world_gen.as_ref().and_then(|wg| build(wg));
    }
    let Some(rt) = world.bunker_zombies.as_mut() else {
        return;
    };
    let physics = &world.physics;
    rt.tick(z, physics, bunker, play, player);
}
