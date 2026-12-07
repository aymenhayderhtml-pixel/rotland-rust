//! Shared helpers for `game/tests/all`.

use glam::IVec2;
use physics::{CHUNK_SAMPLES, PhysicsWorld};

/// Flat ground over the origin chunk (`x` and `z` in `0..64`).
pub fn flat_world() -> PhysicsWorld {
    flat_world_range(0)
}

/// Flat ground over chunks `(cx, cz)` with both coordinates in `-radius..=radius`.
pub fn flat_world_range(radius: i32) -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    let heights = vec![0.0f32; CHUNK_SAMPLES * CHUNK_SAMPLES];
    for cz in -radius..=radius {
        for cx in -radius..=radius {
            world.add_ground_chunk(IVec2::new(cx, cz), &heights);
        }
    }
    world
}
