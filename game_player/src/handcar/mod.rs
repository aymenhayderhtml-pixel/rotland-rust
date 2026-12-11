//! The rail handcar: pumped along the train loop, with the train car upgrades bought at stations.

mod config;
mod save;
mod state;
#[cfg(test)]
mod tests;
mod upgrades;

pub use config::{HandcarConfig, UpgradeConfig};
pub use save::{KEY as SAVE_KEY, from_value, to_value};
pub use state::{HandcarEvent, HandcarState};
pub use upgrades::{CarUpgrade, CarUpgrades, turret_target};
