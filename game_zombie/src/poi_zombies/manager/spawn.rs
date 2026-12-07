//! Waking buildings and spawning their zombies.

use glam::Vec3;
use world::DotnetRandom;

use super::PoiZombies;
use super::super::types::{PoiSpawn, PoiZombieSite};
use game_core::loot::crate_seed;

impl PoiZombies {
    /// Wakes buildings within wake range that are not yet visited.
    /// Returns spawn requests with world positions computed from POI position/yaw and marker offsets.
    /// Respects the active zombie cap: buildings wait when cap would be exceeded, remaining unvisited.
    // Godot: PoiManager.cs Tick / Wake
    pub fn update(
        &mut self,
        player: Vec3,
        sites: &[PoiZombieSite],
        alive_zombies: usize,
    ) -> Vec<PoiSpawn> {
        let mut spawns = Vec::new();
        let mut current_active = alive_zombies.max(self.awake.len());

        for site in sites {
            if self.visited.contains(&site.poi_id) {
                continue;
            }

            let dx = player.x - site.position.x;
            let dz = player.z - site.position.z;
            let flat_dist = (dx * dx + dz * dz).sqrt();
            if flat_dist > self.approach_distance {
                continue;
            }

            let def = self.config.get(&site.building_id);
            let wake_height_m = def.map_or(0.0, |d| d.wake_height_m);
            if wake_height_m > 0.0 && (player.y - site.position.y).abs() > wake_height_m {
                continue;
            }

            let (min_z, max_z) = if let Some(def) = def {
                (def.zombies[0], def.zombies[1])
            } else {
                let n = site.spawn_points.len() as i32;
                (n, n)
            };

            let count = if min_z <= max_z && max_z > 0 {
                let seed = crate_seed(self.world_seed, &site.poi_id);
                let mut rng = DotnetRandom::new(seed);
                rng.next_range(min_z, max_z + 1).max(0) as usize
            } else {
                0
            };

            // Subway rooms (`ignorePoiCap`) wake even when the cap is full (R46a-07).
            let ignores_cap = def.is_some_and(|d| d.ignore_poi_cap);
            if count > 0 && !ignores_cap && current_active + count > self.max_active_zombies {
                continue;
            }

            self.visited.insert(site.poi_id.clone());

            if count == 0 || site.spawn_points.is_empty() {
                self.remaining.insert(site.poi_id.clone(), 0);
                continue;
            }

            *self.pending_spawns.entry(site.poi_id.clone()).or_default() += count;
            current_active += count;

            // A building may name the looks its zombies draw (R42 places do: police station, hospital...).
            let models = self
                .config
                .get(&site.building_id)
                .map(|def| def.zombie_models.clone())
                .unwrap_or_default();

            let rot = glam::Quat::from_rotation_y(site.yaw);
            for i in 0..count {
                let marker = site.spawn_points[i % site.spawn_points.len()];
                let pos = site.position + rot * marker;
                let kind = self.pick_kind_for(&site.building_id);
                let model = self.pick_model(&models);
                spawns.push(PoiSpawn::new(&site.poi_id, pos, kind).with_model(model));
            }
        }

        spawns
    }

    /// Registers a newly spawned zombie for a building lot.
    // Godot: PoiManager.cs NoteLeft / Wake
    pub fn on_zombie_spawned(&mut self, poi_id: &str, zombie_id: u64) {
        self.visited.insert(poi_id.to_string());
        self.zombie_to_poi.insert(zombie_id, poi_id.to_string());
        self.awake.insert(zombie_id);
        if let Some(pending) = self.pending_spawns.get_mut(poi_id)
            && *pending > 0
        {
            *pending -= 1;
        }
        *self.remaining.entry(poi_id.to_string()).or_default() += 1;
    }

    /// Picks a zombie type id using SpawnerRng and SpawnConfig.
    // Godot: PoiManager.cs PickTypeId
    pub fn pick_kind(&mut self) -> String {
        if let Some(cfg) = &self.spawn_config {
            cfg.pick_type_id(&mut self.spawner_rng, self.is_night).to_string()
        } else {
            "walker".to_string()
        }
    }

    /// Picks a zombie kind for a specific building (stairwells get crawlers/walkers by day, no runners).
    fn pick_kind_for(&mut self, building_id: &str) -> String {
        if building_id == "tw_stair_flight_z" && !self.is_night {
            // new: DECISIONS 2026-11-27 (stairwell landings: mostly crawlers/walkers, no runners by day)
            if self.spawner_rng.next_f32() < 0.6 {
                return "crawler".to_string();
            }
            return "walker".to_string();
        }
        self.pick_kind()
    }

    /// Picks one look from a building's `zombieModels`, or None if it names none.
    /// Deterministic: it draws from the manager's own rng, like `pick_kind`.
    fn pick_model(&mut self, models: &[String]) -> Option<String> {
        if models.is_empty() {
            return None;
        }
        let pick = (self.spawner_rng.next_f32() * models.len() as f32) as usize;
        models.get(pick).cloned()
    }
}
