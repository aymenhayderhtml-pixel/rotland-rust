//! The fire grid (R89): cells of `cell_m` metres that burn, spread, go out or turn to char.
//! Pure: the caller passes the fuel of a point (`sample`) and the camp-safe test (`safe`).

use std::collections::{BTreeMap, VecDeque};

use glam::Vec2;

use super::config::{FireConfig, FuelKind};
use super::spread::{roll, spread_rate};

/// Fuel cache size; past this the cache is cleared (the fuel of a point never changes).
const FUEL_CACHE_MAX: usize = 20_000; // new: DECISIONS 2026-12-06 (R89 fuel cache cap, memory only)

/// The state of a cell that is not plain ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CellState {
    /// On fire. `pool` marks a molotov flame pool on bare ground (it goes out, no char, no spread).
    Burning { intensity: f32, left_s: f32, pool: bool },
    /// Burnt to char; the mark stays until the oldest are dropped (`max_burnt`).
    Burnt,
}

/// What the weather is doing to the fire this step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FireEnv {
    /// Wind in m/s (x, z).
    pub wind: Vec2,
    /// Wetness of the ground, 0..1.
    pub wetness: f32,
    /// True while it rains (or storms): fire goes out.
    pub raining: bool,
}

/// How many cells are in each state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FireCounts {
    pub burning: usize,
    pub pools: usize,
    pub burnt: usize,
}

/// The whole fire state of the world (cells that are not plain ground).
pub struct FireGrid {
    cfg: FireConfig,
    seed: u64,
    step_no: u64,
    cells: BTreeMap<(i32, i32), CellState>,
    fuel: BTreeMap<(i32, i32), FuelKind>,
    burnt: VecDeque<(i32, i32)>,
}

impl FireGrid {
    /// An empty grid (no fire) with this config and seed.
    pub fn new(cfg: FireConfig, seed: u64) -> Self {
        Self {
            cfg,
            seed,
            step_no: 0,
            cells: BTreeMap::new(),
            fuel: BTreeMap::new(),
            burnt: VecDeque::new(),
        }
    }

    pub fn cfg(&self) -> &FireConfig {
        &self.cfg
    }

    /// The cell a world point (x, z) is in.
    pub fn cell_of(&self, p: Vec2) -> (i32, i32) {
        ((p.x / self.cfg.cell_m).floor() as i32, (p.y / self.cfg.cell_m).floor() as i32)
    }

    /// The centre of a cell in world metres (x, z).
    pub fn centre(&self, cell: (i32, i32)) -> Vec2 {
        Vec2::new((cell.0 as f32 + 0.5) * self.cfg.cell_m, (cell.1 as f32 + 0.5) * self.cfg.cell_m)
    }

    /// The state of a cell, or None for plain ground.
    pub fn state(&self, cell: (i32, i32)) -> Option<CellState> {
        self.cells.get(&cell).copied()
    }

    /// Fuel of a cell, sampled once at its centre and then remembered.
    pub fn fuel_at(&mut self, cell: (i32, i32), sample: &impl Fn(Vec2) -> FuelKind) -> FuelKind {
        if let Some(k) = self.fuel.get(&cell) {
            return *k;
        }
        if self.fuel.len() >= FUEL_CACHE_MAX {
            self.fuel.clear();
        }
        let centre = self.centre(cell);
        let kind = sample(centre);
        self.fuel.insert(cell, kind);
        kind
    }

    /// How many cells are burning, in a flame pool, and burnt.
    pub fn counts(&self) -> FireCounts {
        let mut c = FireCounts::default();
        for s in self.cells.values() {
            match s {
                CellState::Burning { pool: true, .. } => {
                    c.burning += 1;
                    c.pools += 1;
                }
                CellState::Burning { .. } => c.burning += 1,
                CellState::Burnt => c.burnt += 1,
            }
        }
        c
    }

    /// Burning cells as (centre, intensity, pool), in a fixed order.
    pub fn burning_cells(&self) -> Vec<(Vec2, f32, bool)> {
        self.cells
            .iter()
            .filter_map(|(k, s)| match s {
                CellState::Burning { intensity, pool, .. } => Some((self.centre(*k), *intensity, *pool)),
                CellState::Burnt => None,
            })
            .collect()
    }

    /// Every cell that is burning or burnt, in a fixed order.
    pub fn lit_cells(&self) -> Vec<(i32, i32)> {
        self.cells.keys().copied().collect()
    }

    /// Char marks as cell centres, oldest first.
    pub fn burnt_cells(&self) -> Vec<Vec2> {
        self.burnt.iter().map(|k| self.centre(*k)).collect()
    }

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

    /// Advances the fire by `dt` seconds. Every burning cell rises, burns out to char and goes out in
    /// rain or on soaked ground. Only cells within `sim_radius_m` of `centre` (the player) spread to
    /// burnable neighbours (wind and wetness decide how fast), so far fire cannot grow.
    pub fn step(
        &mut self,
        dt: f32,
        env: &FireEnv,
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

    /// Drops the oldest char marks past `max_burnt`.
    fn trim_burnt(&mut self) {
        while self.burnt.len() > self.cfg.max_burnt {
            let Some(old) = self.burnt.pop_front() else { break };
            if self.cells.get(&old) == Some(&CellState::Burnt) {
                self.cells.remove(&old);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_cfg() -> FireConfig {
        FireConfig::load().expect("data/fire.json loads")
    }

    fn ignite_area_uncached_ref(
        grid: &mut FireGrid,
        centre: Vec2,
        radius: f32,
        pool_s: f32,
        sample: &impl Fn(Vec2) -> FuelKind,
        safe: &impl Fn(Vec2) -> bool,
    ) -> usize {
        let cell_m = grid.cfg.cell_m;
        let reach = (radius / cell_m).ceil() as i32 + 1;
        let (cx, cz) = grid.cell_of(centre);
        let mut lit = 0;
        for dz in -reach..=reach {
            for dx in -reach..=reach {
                let cell = (cx + dx, cz + dz);
                let c = grid.centre(cell);
                if c.distance(centre) > radius || grid.cells.contains_key(&cell) || safe(c) {
                    continue;
                }
                if grid.counts().burning >= grid.cfg.max_burning {
                    return lit;
                }
                let kind = grid.fuel_at(cell, sample);
                let def = grid.cfg.fuel.def(kind);
                if def.burnable {
                    grid.cells.insert(cell, CellState::Burning { intensity: 1.0, left_s: def.burn_s, pool: false });
                    lit += 1;
                } else if pool_s > 0.0 && kind == FuelKind::Bare {
                    grid.cells.insert(cell, CellState::Burning { intensity: 1.0, left_s: pool_s, pool: true });
                    lit += 1;
                }
            }
        }
        lit
    }

    fn step_uncached_ref(
        grid: &mut FireGrid,
        dt: f32,
        env: &FireEnv,
        centre: Vec2,
        sample: &impl Fn(Vec2) -> FuelKind,
        safe: &impl Fn(Vec2) -> bool,
    ) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        grid.step_no += 1;
        let wet = env.wetness.clamp(0.0, 1.0);
        let quenched = env.raining || wet >= grid.cfg.wet_out;
        let sim_r = grid.cfg.sim_radius_m;
        let active: Vec<((i32, i32), CellState)> = grid
            .cells
            .iter()
            .filter(|(_, s)| matches!(s, CellState::Burning { .. }))
            .map(|(k, s)| (*k, *s))
            .collect();
        let mut lit: Vec<((i32, i32), f32)> = Vec::new();
        for (key, state) in active {
            let CellState::Burning { mut intensity, mut left_s, pool } = state else { continue };
            if quenched {
                intensity -= grid.cfg.douse_per_s * dt;
                if intensity <= 0.0 {
                    grid.cells.remove(&key);
                } else {
                    grid.cells.insert(key, CellState::Burning { intensity, left_s, pool });
                }
                continue;
            }
            intensity = (intensity + grid.cfg.rise_per_s * dt).min(1.0);
            left_s -= dt;
            if left_s <= 0.0 {
                if pool {
                    grid.cells.remove(&key);
                } else {
                    grid.cells.insert(key, CellState::Burnt);
                    grid.burnt.push_back(key);
                    grid.trim_burnt();
                }
                continue;
            }
            grid.cells.insert(key, CellState::Burning { intensity, left_s, pool });
            if pool || grid.centre(key).distance(centre) > sim_r {
                continue;
            }
            for (i, (dx, dz)) in [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().enumerate() {
                let nb = (key.0 + dx, key.1 + dz);
                if grid.cells.contains_key(&nb) || safe(grid.centre(nb)) {
                    continue;
                }
                let kind = grid.fuel_at(nb, sample);
                let def = grid.cfg.fuel.def(kind);
                let dir = Vec2::new(dx as f32, dz as f32);
                let rate = spread_rate(&grid.cfg, &def, intensity, dir, env.wind, wet);
                let step_tag = grid.step_no.wrapping_mul(4).wrapping_add(i as u64);
                if rate > 0.0 && roll(grid.seed, nb, step_tag) < rate * dt {
                    lit.push((nb, def.burn_s));
                }
            }
        }
        for (nb, burn_s) in lit {
            if grid.cells.contains_key(&nb) || grid.counts().burning >= grid.cfg.max_burning {
                continue;
            }
            let intensity = grid.cfg.ignite_intensity;
            grid.cells.insert(nb, CellState::Burning { intensity, left_s: burn_s, pool: false });
        }
    }

    #[test]
    fn burning_cap_is_respected() {
        let mut cfg = test_cfg();
        cfg.max_burning = 2;
        let mut grid = FireGrid::new(cfg, 7);
        let grass = |_: Vec2| FuelKind::Grass;
        let nowhere = |_: Vec2| false;
        let lit = grid.ignite_area(Vec2::ZERO, 20.0, 0.0, &grass, &nowhere);
        assert_eq!(lit, 2);
        assert!(grid.counts().burning <= 2);

        let env = FireEnv { wind: Vec2::new(3.0, 0.0), wetness: 0.0, raining: false };
        for _ in 0..25 {
            grid.step(0.2, &env, Vec2::ZERO, &grass, &nowhere);
            assert!(grid.counts().burning <= 2);
        }
    }

    #[test]
    fn cached_burning_count_matches_uncached_on_small_grid() {
        let mut cfg = test_cfg();
        cfg.max_burning = 9;
        let mut fast = FireGrid::new(cfg.clone(), 42);
        let mut reference = FireGrid::new(cfg, 42);

        let sample = |p: Vec2| {
            if (p.x as i32 + p.y as i32).rem_euclid(5) == 0 {
                FuelKind::Bare
            } else {
                FuelKind::Grass
            }
        };
        let safe = |p: Vec2| p.x < -8.0;

        let lit_fast = fast.ignite_area(Vec2::ZERO, 4.0, 2.0, &sample, &safe);
        let lit_ref = ignite_area_uncached_ref(&mut reference, Vec2::ZERO, 4.0, 2.0, &sample, &safe);
        assert_eq!(lit_fast, lit_ref);
        assert_eq!(fast.cells, reference.cells);

        let env = FireEnv { wind: Vec2::new(3.5, 1.0), wetness: 0.1, raining: false };
        for _ in 0..30 {
            fast.step(0.25, &env, Vec2::ZERO, &sample, &safe);
            step_uncached_ref(&mut reference, 0.25, &env, Vec2::ZERO, &sample, &safe);
            assert_eq!(fast.cells, reference.cells);
            assert_eq!(fast.burnt, reference.burnt);
            assert_eq!(fast.counts(), reference.counts());
        }
    }
}
