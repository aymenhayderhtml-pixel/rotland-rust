//! Mine zombie runtime (MINE-7).
//!
//! While the player is inside the mine, the spawn points of the parts within `visibleHops` graph
//! hops are woken through the normal zombie system (same models, pooling, chase/attack as the
//! subway/POI zombies). Leaving the mine despawns them; killed points stay dead until
//! `respawnDays` pass and the dead map is saved under the `mine_zombies` extra-systems key.
//! Pure point selection lives in `game_zombie::mine_spawn`.

use std::collections::HashMap;

use game::{mine_spawn_points, MineSpawnPoint, MineZombieConfig};
use glam::Vec3;
use physics::PhysicsWorld;
use world::mine::MineSite;
use world::WorldGenerator;

use crate::app::state::{PlaySide, RenderState, WorldState};
use crate::mine::MineWorld;
use crate::zombies::Zombies;

/// Extra-systems save id for the mine zombie dead map (the new `mine_zombies` save key).
pub const MINE_ZOMBIES_SAVE_ID: &str = "mine_zombies";

/// The mine's zombie runtime: selected spawn points, the live point->zombie map and killed days.
pub struct MineZombieRuntime {
    points: Vec<MineSpawnPoint>,
    config: MineZombieConfig,
    site: MineSite,
    /// point id -> zombie id currently spawned and tracked.
    spawned: HashMap<String, u64>,
    /// point id -> game day it was killed; the point stays dead until respawn days pass.
    dead: HashMap<String, u32>,
}

impl MineZombieRuntime {
    /// Per-frame update while a mine exists. `physics` is passed separately so the caller can
    /// borrow it disjointly from the runtime stored on `WorldState`.
    fn tick(
        &mut self,
        z: &mut Zombies,
        physics: &PhysicsWorld,
        mine: &MineWorld,
        play: &mut PlaySide,
        player: Vec3,
    ) {
        let day = play.clock.day.max(0) as u32;
        let (inside, hops) = mine.zombie_graph(player);
        if !inside {
            self.despawn_all(z);
            return;
        }
        self.clear_respawned(day);
        self.reconcile_deaths(z, day);
        self.activate(z, physics, mine, &hops, player, play);
    }

    /// Despawns every currently spawned mine zombie (used when the player leaves the mine).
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
        let respawn_days = self.config.respawn_days; // data: mine.json zombies.respawnDays
        self.dead.retain(|_id, dead_day| {
            let elapsed = day.saturating_sub(*dead_day);
            elapsed < respawn_days
        });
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
        mine: &MineWorld,
        hops: &[usize],
        player: Vec3,
        play: &mut PlaySide,
    ) {
        let max_hops = mine.inside().def.draw.visible_hops; // data: inside_worlds.json draw.visibleHops
        let max_awake = self.config.max_awake as usize; // data: mine.json zombies.maxAwake

        let mut candidates: Vec<&MineSpawnPoint> = self
            .points
            .iter()
            .filter(|p| {
                let in_hops = hops.get(p.part).is_some_and(|&h| h <= max_hops);
                let free = !self.spawned.contains_key(&p.id) && !self.dead.contains_key(&p.id);
                in_hops && free
            })
            .collect();

        // Nearest first, so the awake cap is spent on zombies around the player.
        candidates.sort_by(|a, b| {
            let wa = self.site.to_world(a.local).distance_squared(player);
            let wb = self.site.to_world(b.local).distance_squared(player);
            wa.total_cmp(&wb)
        });

        let mut awake = self.spawned.len();
        for p in candidates {
            if awake >= max_awake {
                break;
            }
            let world_pos = mine.local_to_world(p.local);
            // Stand on the cave floor: raycast down through the mine colliders (solid.rs).
            let Some(floor_y) = mine.floor_under(physics, world_pos) else {
                continue;
            };
            let at = Vec3::new(world_pos.x, floor_y, world_pos.z);
            if let Some(zid) = crate::rot_adapt_play::spawn_adapted(&mut play.rot_adapt, &play.region_play, z, &self.config.kind, at, None) {
                // MINE-8C: never skip a mine zombie's step for the far LOD. The mine is enclosed
                // (the player only sees a few metres) and at most `zombies.maxAwake` are awake, so
                // the saved work is tiny while a skipped zombie's drawn animation would freeze.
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

/// Builds the runtime for a world generator. None when the world has no mine or its data is bad.
pub fn build(world_gen: &WorldGenerator) -> Option<MineZombieRuntime> {
    let placement = world_gen.mine_placement()?;
    let config = match MineZombieConfig::load() {
        Ok(c) => c,
        Err(e) => {
            log::warn!("mine zombies: {e}; no mine zombies");
            return None;
        }
    };
    let def = match crate::inside_world::mine_entry() {
        Ok(def) => def,
        Err(e) => {
            log::warn!("mine zombies: {e}; no mine zombies");
            return None;
        }
    };
    let seed = world_gen.seed();
    let points = mine_spawn_points(&placement.cfg, &def.outside_parts, seed, &config);
    Some(MineZombieRuntime {
        points,
        config,
        site: placement.site,
        spawned: HashMap::new(),
        dead: HashMap::new(),
    })
}

/// Per-frame hook called from the POI/subway zombie step. Lazily builds the runtime on first use.
pub fn step(
    z: &mut Zombies,
    world: &mut WorldState,
    render: &RenderState,
    play: &mut PlaySide,
    player: Vec3,
) {
    let Some(mine) = render.mine.as_ref() else {
        return;
    };
    if world.mine_zombies.is_none() {
        // Lazy build on the first mine tick; the RHS borrows only world_gen and returns owned data.
        world.mine_zombies = world.world_gen.as_ref().and_then(|wg| build(wg));
    }
    let Some(rt) = world.mine_zombies.as_mut() else {
        return;
    };
    // Disjoint field borrows: the runtime lives on `mine_zombies`, physics is another field.
    let physics = &world.physics;
    rt.tick(z, physics, mine, play, player);
}
