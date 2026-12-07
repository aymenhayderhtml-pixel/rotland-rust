//! Stable per-chunk seeds for scatter placement.

use glam::IVec2;

use super::placement::ScatterPlacer;

impl ScatterPlacer {
    pub fn stable_seed(world_seed: i32, coord: IVec2) -> i32 {
        let mut h = 2166136261u32; // moved: world/src/scatter.rs
        h = Self::mix(h ^ (world_seed as u32));
        h = Self::mix(h ^ (coord.x as u32));
        h = Self::mix(h ^ (coord.y as u32));
        h as i32
    }

    fn mix(mut h: u32) -> u32 {
        h ^= h >> 16; // moved: world/src/scatter.rs
        h = h.wrapping_mul(0x7feb352d);
        h ^= h >> 15; // moved: world/src/scatter.rs
        h = h.wrapping_mul(0x846ca68b);
        h ^= h >> 16; // moved: world/src/scatter.rs
        h
    }
}
