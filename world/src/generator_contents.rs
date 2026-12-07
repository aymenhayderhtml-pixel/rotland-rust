//! Chunk contents: POIs, props, extras and loot crates for one chunk.
//!
//! Split by topic; the public methods stay on `WorldGenerator`.

mod contents;
mod crates;
mod extras;
mod props;

use glam::{IVec2, Vec2};

use crate::generator::WorldGenerator;

#[inline]
fn in_chunk(p: Vec2, coord: IVec2) -> bool {
    let cx = (p.x / WorldGenerator::CHUNK_SIZE).floor() as i32;
    let cy = (p.y / WorldGenerator::CHUNK_SIZE).floor() as i32;
    cx == coord.x && cy == coord.y
}
