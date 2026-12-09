//! What worn vehicle parts do to driving (V3).
//!
//! A low engine slows the car and may stall it, a dead battery means no start, flat tires
//! lose grip and a damaged tank leaks petrol. Pure numbers, easy to test.

use super::config::VehiclePartsConfig;
use super::state::{PartKind, VehicleParts};

/// The driving effects of the current part health.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DriveEffects {
    /// Top speed multiplier (engine and chassis).
    pub top_speed_mul: f32,
    /// Acceleration multiplier (engine).
    pub accel_mul: f32,
    /// False when the battery is dead: the engine will not start.
    pub can_start: bool,
    /// Grip multiplier (tires).
    pub grip_mul: f32,
    /// Petrol lost per second while the engine runs (fuel tank).
    pub fuel_leak_lps: f32,
    /// Chance per second that a weak engine stalls.
    pub stall_chance_per_sec: f32,
}

impl DriveEffects {
    /// True when any part changes the drive (so callers can skip the extra work).
    pub fn is_impaired(&self) -> bool {
        self.top_speed_mul < 0.999
            || self.accel_mul < 0.999
            || !self.can_start
            || self.grip_mul < 0.999
            || self.fuel_leak_lps > 0.0
            || self.stall_chance_per_sec > 0.0
    }
}

/// A healthy vehicle's effects.
impl Default for DriveEffects {
    fn default() -> Self {
        Self {
            top_speed_mul: 1.0,
            accel_mul: 1.0,
            can_start: true,
            grip_mul: 1.0,
            fuel_leak_lps: 0.0,
            stall_chance_per_sec: 0.0,
        }
    }
}

fn lerp(from: f32, to: f32, t: f32) -> f32 {
    from + (to - from) * t.clamp(0.0, 1.0)
}

/// The effects using the shared config from `data/vehicle_parts.json`.
pub fn drive_effects(parts: &VehicleParts) -> DriveEffects {
    drive_effects_with(parts, VehiclePartsConfig::shared())
}

/// The effects using an explicit config (tests, tools).
pub fn drive_effects_with(parts: &VehicleParts, cfg: &VehiclePartsConfig) -> DriveEffects {
    let engine = parts.get(PartKind::Engine);
    let engine_speed = if engine >= cfg.engine.low_at {
        1.0
    } else {
        lerp(
            cfg.engine.min_speed_mul,
            1.0,
            engine / cfg.engine.low_at.max(f32::EPSILON),
        )
    };
    let chassis_speed = lerp(cfg.chassis.min_speed_mul, 1.0, parts.get(PartKind::Chassis));

    let tires = parts.get(PartKind::Tires);
    let grip_mul = if tires >= cfg.tires.flat_below {
        1.0
    } else {
        lerp(
            cfg.tires.min_grip_mul,
            1.0,
            tires / cfg.tires.flat_below.max(f32::EPSILON),
        )
    };

    let tank = parts.get(PartKind::FuelTank);
    let fuel_leak_lps = if tank < cfg.fuel_tank.leak_below {
        lerp(
            cfg.fuel_tank.max_leak_litres_per_sec,
            0.0,
            tank / cfg.fuel_tank.leak_below.max(f32::EPSILON),
        )
    } else {
        0.0
    };

    let stall_chance_per_sec = if engine < cfg.engine.stall_below {
        cfg.engine.stall_chance_per_sec
    } else {
        0.0
    };

    DriveEffects {
        top_speed_mul: engine_speed * chassis_speed,
        accel_mul: engine_speed,
        can_start: parts.get(PartKind::Battery) > cfg.battery.dead_below,
        grip_mul,
        fuel_leak_lps,
        stall_chance_per_sec,
    }
}
