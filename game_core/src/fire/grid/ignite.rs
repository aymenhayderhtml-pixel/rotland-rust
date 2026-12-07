//! Area ignition for molotov bursts and explosions.

use glam::Vec2;

use super::super::config::FuelKind;
use super::types::CellState;
use super::FireGrid;

impl FireGrid {
    /// Lights every cell whose centre is within `radius` of `centre` that can burn (a molotov burst
    /// or an explosion). With `pool_s > 0`, bare ground gets a short flame pool too. Camp-safe cells
    /// are skipped. Returns how many cells were lit. The `max_burning` cap applies.
    pub fn ignite_area(
        &mut self,
        centre: Vec2,
        radius: f32,
        pool_s: f32,
        sample: &impl Fn(Vec2) -> FuelKind,
        safe: &impl Fn(Vec2) -> bool,
    ) -> usize {
        let cell_m = self.cfg.cell_m;
        let reach = (radius / cell_m).ceil() as i32 + 1;
        let (cx, cz) = self.cell_of(centre);
        let mut lit = 0;
        let mut burning = self.counts().burning;
        for dz in -reach..=reach {
            for dx in -reach..=reach {
                let cell = (cx + dx, cz + dz);
                let c = self.centre(cell);
                if c.distance(centre) > radius || self.cells.contains_key(&cell) || safe(c) {
                    continue;
                }
                if burning >= self.cfg.max_burning {
                    return lit;
                }
                let kind = self.fuel_at(cell, sample);
                let def = self.cfg.fuel.def(kind);
                if def.burnable {
                    self.cells.insert(cell, CellState::Burning { intensity: 1.0, left_s: def.burn_s, pool: false });
                    burning += 1;
                    lit += 1;
                } else if pool_s > 0.0 && kind == FuelKind::Bare {
                    self.cells.insert(cell, CellState::Burning { intensity: 1.0, left_s: pool_s, pool: true });
                    burning += 1;
                    lit += 1;
                }
            }
        }
        lit
    }
}
