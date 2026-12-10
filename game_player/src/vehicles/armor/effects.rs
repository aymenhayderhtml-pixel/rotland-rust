//! What fitted car armor does to the car's numbers (V10 W6 V2).
//!
//! Multipliers stack (two pieces that slow the car both count), bonuses add up. Pure
//! numbers, so the math is easy to test.

use super::config::VehicleArmorConfig;
use super::state::VehicleArmor;

/// The combined effects of every fitted armor piece.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArmorEffects {
    /// Multiplier on ram damage dealt.
    pub ram_damage_mul: f32,
    /// Multiplier on car damage taken while ramming.
    pub ram_car_damage_mul: f32,
    /// Multiplier on zombie damage to the car.
    pub zombie_grab_mul: f32,
    /// Extra trunk slots.
    pub trunk_slots: usize,
    /// Extra trunk carry weight in kg.
    pub trunk_weight_kg: f32,
    /// Extra fuel capacity in litres.
    pub fuel_litres: f32,
    /// Multiplier on the car's maximum hit points.
    pub max_hp_mul: f32,
    /// Multiplier on top speed.
    pub top_speed_mul: f32,
    /// Multiplier on engine force.
    pub accel_mul: f32,
}

impl Default for ArmorEffects {
    fn default() -> Self {
        Self {
            ram_damage_mul: 1.0,
            ram_car_damage_mul: 1.0,
            zombie_grab_mul: 1.0,
            trunk_slots: 0,
            trunk_weight_kg: 0.0,
            fuel_litres: 0.0,
            max_hp_mul: 1.0,
            top_speed_mul: 1.0,
            accel_mul: 1.0,
        }
    }
}

impl ArmorEffects {
    /// True when any piece changes a number (a bare car skips the extra work).
    pub fn is_armored(&self) -> bool {
        self.ram_damage_mul != 1.0
            || self.ram_car_damage_mul != 1.0
            || self.zombie_grab_mul != 1.0
            || self.trunk_slots > 0
            || self.trunk_weight_kg > 0.0
            || self.fuel_litres > 0.0
            || self.max_hp_mul != 1.0
            || self.top_speed_mul != 1.0
            || self.accel_mul != 1.0
    }

    /// The maximum HP for a base value with this armor.
    pub fn max_hp(&self, base: f32) -> f32 {
        base * self.max_hp_mul
    }

    /// The fuel capacity for a base value with this armor.
    pub fn fuel_capacity(&self, base: f32) -> f32 {
        base + self.fuel_litres
    }
}

/// The effects using the shared config from `data/vehicle_armor.json`.
pub fn armor_effects(armor: &VehicleArmor) -> ArmorEffects {
    armor_effects_with(armor, VehicleArmorConfig::shared())
}

/// The effects using an explicit config (tests, tools).
pub fn armor_effects_with(armor: &VehicleArmor, cfg: &VehicleArmorConfig) -> ArmorEffects {
    let mut fx = ArmorEffects::default();
    for kind in armor.fitted() {
        let up = cfg.upgrade(kind);
        fx.ram_damage_mul *= up.ram_damage_mul;
        fx.ram_car_damage_mul *= up.ram_car_damage_mul;
        fx.zombie_grab_mul *= up.zombie_grab_mul;
        fx.trunk_slots += up.trunk_slots;
        fx.trunk_weight_kg += up.trunk_weight_kg;
        fx.fuel_litres += up.fuel_litres;
        fx.max_hp_mul *= up.max_hp_mul;
        fx.top_speed_mul *= up.top_speed_mul;
        fx.accel_mul *= up.accel_mul;
    }
    fx
}
