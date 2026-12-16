//! Motorbike exhaust smoke: a small grey puff stream from the pipe while the bike is ridden.
//! Preset `bikeExhaust` in `data/particles.json`; the rate grows with throttle.

use game::particles::spawn_steady;
use glam::Vec3;

use super::ParticleFx;

/// Emitter slot for the exhaust, above campfires (<256) and fire cells (256+).
const EXHAUST_SLOT: usize = 1024; // new: DECISIONS 2026-12-16 (bike exhaust emitter slot)

impl ParticleFx {
    /// Puffs at `pipe` drifting along `back` (the bike's rear). `throttle` 0..1 scales the rate
    /// from idle (40%) to full.
    pub fn spawn_exhaust(&mut self, dt: f32, pipe: Vec3, back: Vec3, throttle: f32) {
        let Some(p) = self.preset("bikeExhaust") else { return };
        let k = 0.4 + 0.6 * throttle.clamp(0.0, 1.0); // new: DECISIONS 2026-12-16 (idle puffs at 40%)
        let n = self.fire_emitters.smoke(EXHAUST_SLOT, p.rate * k, dt);
        if n == 0 {
            return;
        }
        let seed = self.next_seed();
        let dir = (back + Vec3::Y * 0.3).normalize_or_zero();
        spawn_steady(&mut self.pool, &p, pipe, dir, n, seed);
    }
}
