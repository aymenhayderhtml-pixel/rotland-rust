//! The motor boat's own state: repaired or wreck, health, fuel and whether the player found it.

use serde::{Deserialize, Serialize};

use super::motor_config::MotorConfig;

/// Motor boat state. The default value is a wreck (not repaired, no fuel, not found).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MotorState {
    pub repaired: bool,
    pub health: f32,
    pub fuel: f32,
    pub found: bool,
}

impl MotorState {
    /// A new wreck: not repaired, no health, no fuel, not found.
    pub fn wreck() -> Self {
        Self::default()
    }

    pub fn is_wrecked(&self) -> bool {
        !self.repaired
    }

    /// Repaired but out of health: it can only be paddled.
    pub fn engine_broken(&self) -> bool {
        self.repaired && self.health <= 0.0
    }

    pub fn has_fuel(&self) -> bool {
        self.fuel > 0.0
    }

    /// True when the engine can run: repaired, healthy and with fuel.
    pub fn engine_running(&self) -> bool {
        self.repaired && self.health > 0.0 && self.has_fuel()
    }

    /// Adds fuel up to the tank size. Returns the litres actually added.
    pub fn add_fuel(&mut self, litres: f32, cfg: &MotorConfig) -> f32 {
        let room = (cfg.tank_litres - self.fuel).max(0.0);
        let added = litres.max(0.0).min(room);
        self.fuel += added;
        added
    }

    /// Uses fuel, never below 0.
    pub fn burn(&mut self, litres: f32) {
        self.fuel = (self.fuel - litres.max(0.0)).max(0.0);
    }
}
