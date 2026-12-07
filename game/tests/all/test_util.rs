//! Shared helpers for `game/tests/all`.

use glam::IVec2;
use physics::{CHUNK_SAMPLES, PhysicsWorld};

/// Flat ground over the origin chunk (`x` and `z` in `0..64`).
pub fn flat_world() -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    let heights = vec![0.0f32; CHUNK_SAMPLES * CHUNK_SAMPLES];
    world.add_ground_chunk(IVec2::new(0, 0), &heights);
    world
}
