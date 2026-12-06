//! R80 wandering mega-herds (S4): rare large hordes patrolling map routes as cheap group data,
//! materializing real zombies only near the player, lured by noise, and saved across sessions.

pub mod config;
pub mod manager;
pub mod route;
pub mod state;
#[cfg(test)]
mod tests;

pub use config::{MegaHerdConfig, TypeWeight};
pub use manager::{MegaHerdManager, MegaHerdOrders, MegaHerdSpawn, MegaHerdWarning};
pub use route::RouteGraph;
pub use state::{MegaHerd, MegaHerdRecord, MegaHerdSaveState, dir_from_yaw};
