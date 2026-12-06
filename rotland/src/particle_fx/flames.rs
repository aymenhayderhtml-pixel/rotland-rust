//! Grass-fire flames and smoke (R89): one flame emitter and one smoke emitter per burning cell
//! (nearest first, the caller caps the count). Smoke drifts downwind. Presets: `fireFlame` and
//! `fireSmoke` in `data/particles.json`.

use game::particles::spawn_steady;
use glam::{Vec2, Vec3};

use super::ParticleFx;

/// Emitter slots for fire cells start here, so they never share a counter with campfires.
const FIRE_SLOT_BASE: usize = 256; // new: DECISIONS 2026-12-06 (R89 emitter slot offset; campfires stay below)

impl ParticleFx {
    /// Spawns flames and smoke for the burning cells: `cells` is (base point, intensity 0..1).
    /// Each cell's rate scales with its intensity. Nothing is spawned without the presets.
    pub fn spawn_fire(&mut self, dt: f32, cells: &[(Vec3, f32)], wind: Vec2) {
        // No fire: spawn nothing and draw no seed, so the campfire particles keep their pattern.
        if cells.is_empty() {
            return;
        }
        let Some(flame) = self.preset("fireFlame") else { return };
        let smoke = self.preset("fireSmoke");
        let seed = self.next_seed();
        let drift = if wind.length_squared() > 0.0 {
            Vec3::new(wind.x, 0.8, wind.y).normalize()
        } else {
            Vec3::Y
        };
        for (i, (base, intensity)) in cells.iter().enumerate() {
            let slot = FIRE_SLOT_BASE + i;
            let k = intensity.clamp(0.0, 1.0);
            let n_flame = self.fire_emitters.flame(slot, flame.rate * k, dt);
            let s = seed.wrapping_add(i as u64 * 37);
            spawn_steady(&mut self.pool, &flame, *base, Vec3::Y, n_flame, s);
            if let Some(sm) = smoke.as_ref() {
                let n_smoke = self.fire_emitters.smoke(slot, sm.rate * k, dt);
                spawn_steady(&mut self.pool, sm, *base + Vec3::Y * 0.5, drift, n_smoke, s ^ 0x5A);
            }
        }
    }
}
