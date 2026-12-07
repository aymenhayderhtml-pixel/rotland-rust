//! Cell state, fire environment and state counts.

use glam::Vec2;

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
