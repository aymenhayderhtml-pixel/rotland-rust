//! # game_zombie
//!
//! Zombie AI, hordes, flowfields, spawners, director, POI zombies, and zombie voices.

pub mod adapt;
pub mod director;
pub mod flowfield;
mod flowfield_scan;
pub mod horse_target;
pub mod horde;
pub mod metro_spawn;
#[cfg(test)]
mod metro_spawn_tests;
pub mod mine_spawn;
pub mod night_chase;
#[cfg(test)]
mod mine_spawn_tests;
pub mod nests;
pub mod poi_zombies;
pub mod spawner;
pub mod spawner_config;
pub mod street_herds;
pub mod stadium_horde;
#[cfg(test)]
mod stadium_horde_tests;
#[cfg(test)]
mod metro_spawn_park_tests;
pub mod zombie;
pub mod zombie_voices;
pub mod bosses;
pub mod chasing;
pub mod crowd;
pub mod far_lod;
pub mod horde_tactics;
pub mod influence;
pub mod wandering_herds;

pub use director::*;
pub use flowfield::FlowField;
pub use horde::*;
pub use metro_spawn::*;
pub use mine_spawn::*;
pub use nests::{
    place_nests, wave_offsets, Nest, NestAnchor, NestConfigData, NestHit, NestLootEntry, NestReward,
    NestSpot, Nests, NESTS_SAVE_ID,
};
pub use poi_zombies::*;
pub use spawner::{
    ActiveZombie, CampDensityRule, SpawnConfig, SpawnConfigData, SpawnContext, SpawnOrder,
    SpawnOrders, SpawnTypeEntry, SpawnTypeTable, Spawner, SpawnerRng,
};
pub use street_herds::*;
pub use zombie::*;
pub use zombie_voices::*;
