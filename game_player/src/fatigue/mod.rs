//! Fatigue bar (V10 W8 S7): pure logic, numbers in `data/fatigue.json`.

pub mod config;
pub mod state;

#[cfg(test)]
mod tests;

pub use config::FatigueConfig;
pub use state::FatigueState;
