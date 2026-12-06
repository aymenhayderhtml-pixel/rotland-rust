//! Ragdolls (R86): active rag-doll bodies for zombies killed near the player. Pure rules here:
//! `config.rs` (`data/ragdoll.json`), `layout.rs` (capsules from the rig's bones), `bones.rs`
//! (joint to segment mapping), `pool.rs` (cap, corpse lifetime, sinking, settle). The physics
//! bodies are in `physics/src/ragdoll.rs`; the game hooks are in `rotland/src/zombies/ragdoll*`.

mod bones;
mod config;
mod layout;
mod pool;
#[cfg(test)]
mod tests;

pub use bones::{joint_anchors, joint_globals, joint_offsets};
pub use config::{RagdollConfig, RagdollConfigError, SegmentDef};
pub use layout::{plan_segments, plan_segments_omitting, SegmentPlan};
pub use pool::{corpses_to_drop, sink_offset, RagdollPool, SettleTracker};
