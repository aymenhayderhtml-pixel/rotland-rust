//! The fire grid (R89): cells of `cell_m` metres that burn, spread, go out or turn to char.
//! Pure: the caller passes the fuel of a point (`sample`) and the camp-safe test (`safe`).

use std::collections::{BTreeMap, VecDeque};

use super::config::{FireConfig, FuelKind};

mod access;
mod ignite;
mod step;
mod types;
#[cfg(test)]
mod tests;

pub use types::{CellState, FireCounts, FireEnv};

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
