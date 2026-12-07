//! Clear tracking, death/despawn bookkeeping and despawn distance checks.

use glam::Vec3;

use super::PoiZombies;

impl PoiZombies {
    /// True once the building has woken and none of its zombies are left alive.
    // Godot: PoiManager.cs IsCleared
    pub fn is_cleared(&self, poi_id: &str) -> bool {
        if !self.visited.contains(poi_id) {
            return false;
        }
        let rem = self.remaining.get(poi_id).copied().unwrap_or(0);
        let pending = self.pending_spawns.get(poi_id).copied().unwrap_or(0);
        rem + pending == 0
    }

    /// Returns sorted list of all visited POI ids.
    // Godot: PoiManager.cs VisitedIds
    pub fn visited_ids(&self) -> Vec<String> {
        let mut list: Vec<String> = self.visited.iter().cloned().collect();
        list.sort();
        list
    }

    /// Total alive or pending zombies for a specific POI.
    pub fn remaining_zombies(&self, poi_id: &str) -> usize {
        let rem = self.remaining.get(poi_id).copied().unwrap_or(0);
        let pending = self.pending_spawns.get(poi_id).copied().unwrap_or(0);
        rem + pending
    }

    /// Number of awake zombies currently tracked.
    pub fn awake_count(&self) -> usize {
        self.awake.len()
    }

    /// Test hook: marks a building woken with this many zombies, without spawning any.
    // Godot: PoiManager.cs MarkWokenForTest
    pub fn mark_woken_for_test(&mut self, poi_id: &str, zombies: usize) {
        self.visited.insert(poi_id.to_string());
        self.remaining.insert(poi_id.to_string(), zombies);
        self.pending_spawns.insert(poi_id.to_string(), 0);
    }

    /// Handles a zombie death. If this was the last zombie of a building, returns `Some(cleared_poi_id)`.
    // Godot: PoiManager.cs NoteHomeGone -> NoteLeft
    pub fn on_zombie_died(&mut self, zombie_id: u64) -> Option<String> {
        let poi_id = self.zombie_to_poi.remove(&zombie_id)?;
        self.awake.remove(&zombie_id);

        let rem = self.remaining.entry(poi_id.clone()).or_insert(0);
        *rem = rem.saturating_sub(1);

        let pending = self.pending_spawns.get(&poi_id).copied().unwrap_or(0);
        if *rem == 0 && pending == 0 {
            Some(poi_id)
        } else {
            None
        }
    }

    /// Despawns a building zombie that fell too far behind. Returns `Some(cleared_poi_id)` if all are gone.
    // Godot: PoiManager.cs NoteHomeGone (despawned zombies are gone for good, building does not wait for them)
    pub fn on_zombie_despawned(&mut self, zombie_id: u64) -> Option<String> {
        self.on_zombie_died(zombie_id)
    }

    /// Identifies tracked zombies that are farther than `despawn_dist` from `player`.
    // Godot: PoiManager.cs Tick (Flat(zombie.GlobalPosition, playerPos) > far)
    pub fn check_despawns(&self, player: Vec3, zombie_positions: &[(u64, Vec3)]) -> Vec<u64> {
        let mut to_despawn = Vec::new();
        for &(id, pos) in zombie_positions {
            if self.zombie_to_poi.contains_key(&id) {
                let dx = pos.x - player.x;
                let dz = pos.z - player.z;
                if (dx * dx + dz * dz).sqrt() > self.despawn_dist {
                    to_despawn.push(id);
                }
            }
        }
        to_despawn
    }
}
