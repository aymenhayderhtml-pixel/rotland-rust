//! Zombie logic, pure (no GPU): data from `data/zombies.json`, state, senses and bite timing.

mod acid;
pub mod anim_fade;
pub mod attack;
pub mod brain;
mod brain_actions;
mod brain_extras;
mod brain_helpers;
mod brain_motion;
mod brain_stalker;
pub mod corpses;
pub mod defs;
pub mod grid;
pub mod herd;
pub mod hideouts;
mod rng;
pub mod senses;
pub mod specials;
pub mod specials_biome;
mod specials_brute;
mod specials_crawler;
mod specials_riot;
mod specials_screamer;
mod specials_spitter;
pub mod stalker;
pub mod smooth;
pub mod state;
pub mod steering;
pub mod variation;
pub mod water_rule;

pub use attack::{AttackHit, ZombieAttack};
pub use brain_stalker::{pick_or_repick, stalker_wish};
pub use brain::{AnimClip, BrainInput, BrainOutput, ZombieBrain};
pub use corpses::ZombieCorpses;
pub use defs::{ZombieBehaviourDef, ZombieDef, ZombieDefs};
pub use grid::SpatialGrid;
pub use herd::{find_chasing_near, HerdZombie, ZombieHorde};
pub use senses::{hears, Noise, Senses};
pub use specials::{
    BiteEffect, BloaterConfig, FrozenConfig, HuskConfig, RiotConfig, SpecialConfig,
    SpecialDirective, SpecialEvent, SpecialKind, SpecialSpit, SpecialState, SpitterConfig,
    ToxicBurst, ToxicCloud, ToxicClouds,
};
pub use acid::{AcidBlob, AcidPuddle, AcidPuddles, AcidSplash};
pub use specials_riot::riot_hit_multiplier;
pub use stalker::{is_stalker, may_spawn, stalker_step, StalkerConfig, StalkerStep};
pub use state::ZombieState;
pub use steering::ZombieSteering;
