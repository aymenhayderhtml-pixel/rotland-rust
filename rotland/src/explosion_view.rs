//! Pooled explosion VFX: flash light, growing fireball, rising dark smoke puffs,
//! fading ground scorch circle, and distance-based camera shake trauma.

mod config;
mod mesh;
mod view;

#[allow(unused_imports)]
pub use config::ExplosionConfig;
pub use view::ExplosionView;

/// Maximum simultaneous active explosions in the fixed pool. // data: data/effects.json maxActive
pub const MAX_ACTIVE: usize = 4;
