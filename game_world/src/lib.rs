//! # game_world
//!
//! World entities and combat simulations: animals, dogs, guns firing, melee, melee guard, and projectiles.

pub mod animal_fights;
pub mod animals;
pub mod crows;
pub mod dogs;
pub mod gadgets;
pub mod livestock;
pub mod grenade;
pub mod guns_fire;
pub mod horse_herds;
pub mod horses;
pub mod melee;
pub mod melee_depth;
pub mod melee_guard;
pub mod orders;
pub mod pens;
pub mod projectiles;
pub mod raiders;
pub mod radio;
pub mod region;
pub mod road_events;
pub mod safe_house;

pub use animals::*;
pub use crows::*;
pub use dogs::*;
pub use grenade::*;
pub use guns_fire::*;
pub use horse_herds::*;
pub use horses::*;
pub use melee::*;
pub use melee_depth::{ChargeScale, HitZone, MeleeDepthConfig, charge_scale, zone_damage_mult, zone_for};
pub use melee_guard::{GuardConfig, GuardEvent, GuardInput, GuardState, shove_targets};
pub use projectiles::*;
pub use raiders::*;
pub use radio::*;
