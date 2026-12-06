//! Particles (R85): sparks, smoke, dust and fire as pure data. A capped pool, deterministic
//! emitters and the per-quality budgets (`data/particles.json`). The drawing is in
//! `engine/src/render/particles.rs`; the game hooks are in `rotland/src/particle_fx/`.

mod config;
mod emit;
mod pool;
#[cfg(test)]
mod tests;

pub use config::{Budgets, ParticleConfig, PresetDef};
pub use emit::{hash01, spawn_burst, spawn_steady, RateEmitter};
pub use pool::{instance_of, Particle, ParticleInstance, ParticlePool};
