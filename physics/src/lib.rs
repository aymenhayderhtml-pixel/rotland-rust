//! # physics
//!
//! Rapier3D-based collision and character mover for Rotland.
//!
//! Provides `PhysicsWorld` for managing static terrain chunks, props, and scene queries,
//! and `CharacterMover` for kinematic character movement (`move_and_slide`) matching
//! Godot's `CharacterBody3D` and `PlayerController.cs`.

mod mover;
mod ragdoll;
mod types;
mod world;

#[cfg(test)]
mod ragdoll_tests;

pub use mover::CharacterMover;
pub use ragdoll::{RagdollGround, RagdollId, RagdollSeg, RagdollWorld};
pub use types::{Hit, MoveResult, GROUP_CHARACTER, GROUP_WORLD};
pub use world::{PhysicsWorld, StaticNavShape, CHUNK_CELL, CHUNK_CELLS, CHUNK_SAMPLES, CHUNK_SIZE};

// Re-export Rapier collider handles and math types for convenience
pub use rapier3d::geometry::ColliderHandle;
