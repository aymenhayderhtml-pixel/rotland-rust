//! Terrain generator: state, biome/height queries, and chunk ground meshes.
//!
//! Split by topic; the public items stay reachable as `crate::generator::X`.

mod chunk;
mod height;
mod query;
mod types;

pub use types::{ChunkGround, GroundTriangle, WorldGenerator};
