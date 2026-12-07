//! One simulation step: burn out, douse, spread to neighbours.

use glam::Vec2;

use super::super::config::FuelKind;
use super::super::spread::{roll, spread_rate};
use super::types::CellState;
use super::FireGrid;

impl FireGrid {
    /// Advances the fire by `dt` seconds. Every burning cell rises, burns out to char and goes out in
    /// rain or on soaked ground. Only cells within `sim_radius_m` of `centre` (the player) spread to
    /// burnable neighbours (wind and wetness decide how fast), so far fire cannot grow.
    pub fn step(
        &mut self,
        dt: f32,
        env: &super::FireEnv,
        centre: Vec2,
        sample: &impl Fn(Vec2) -> FuelKind,
        safe: &impl Fn(Vec2) -> bool,
    ) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        self.step_no += 1;
        let wet = env.wetness.clamp(0.0, 1.0);
        let quenched = env.raining || wet >= self.cfg.wet_out;
        let sim_r = self.cfg.sim_radius_m;
        // Every burning cell burns out or goes out (cheap); only cells near the player spread.
        let active: Vec<((i32, i32), CellState)> = self
            .cells
            .iter()
            .filter(|(_, s)| matches!(s, CellState::Burning { .. }))
            .map(|(k, s)| (*k, *s))
            .collect();
        let mut lit: Vec<((i32, i32), f32)> = Vec::new();
        for (key, state) in active {
            let CellState::Burning { mut intensity, mut left_s, pool } = state else { continue };
            if quenched {
                intensity -= self.cfg.douse_per_s * dt;
                if intensity <= 0.0 {
                    self.cells.remove(&key);
                } else {
                    self.cells.insert(key, CellState::Burning { intensity, left_s, pool });
                }
                continue;
            }
            intensity = (intensity + self.cfg.rise_per_s * dt).min(1.0);
            left_s -= dt;
            if left_s <= 0.0 {
                if pool {
                    self.cells.remove(&key);
                } else {
                    self.cells.insert(key, CellState::Burnt);
                    self.burnt.push_back(key);
                    self.trim_burnt();
                }
                continue;
            }
            self.cells.insert(key, CellState::Burning { intensity, left_s, pool });
            if pool || self.centre(key).distance(centre) > sim_r {
                continue;
            }
            for (i, (dx, dz)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().enumerate() {
                let nb = (key.0 + dx, key.1 + dz);
                if self.cells.contains_key(&nb) || safe(self.centre(nb)) {
                    continue;
                }
                let kind = self.fuel_at(nb, sample);
                let def = self.cfg.fuel.def(kind);
                let dir = Vec2::new(dx as f32, dz as f32);
                let rate = spread_rate(&self.cfg, &def, intensity, dir, env.wind, wet);
                let step_tag = self.step_no.wrapping_mul(4).wrapping_add(i as u64);
                if rate > 0.0 && roll(self.seed, nb, step_tag) < rate * dt {
                    lit.push((nb, def.burn_s));
                }
            }
        }
        if !lit.is_empty() {
            let mut burning = self.counts().burning;
            for (nb, burn_s) in lit {
                if burning >= self.cfg.max_burning {
                    break;
                }
                if self.cells.contains_key(&nb) {
                    continue;
                }
                let intensity = self.cfg.ignite_intensity;
                self.cells.insert(nb, CellState::Burning { intensity, left_s: burn_s, pool: false });
                burning += 1;
            }
        }
    }
}
