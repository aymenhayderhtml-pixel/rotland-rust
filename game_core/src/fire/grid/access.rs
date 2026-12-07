//! Basic cell accessors and the fuel cache.

use std::collections::{BTreeMap, VecDeque};

use glam::Vec2;

use super::super::config::{FireConfig, FuelKind};
use super::types::{CellState, FireCounts};
use super::FireGrid;

/// Fuel cache size; past this the cache is cleared (the fuel of a point never changes).
const FUEL_CACHE_MAX: usize = 20_000; // new: DECISIONS 2026-12-06 (R89 fuel cache cap, memory only)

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
}
