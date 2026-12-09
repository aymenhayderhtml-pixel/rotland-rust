//! Salvaging wrecks for parts (V3): how long it takes, what it gives, and the hold state.

use crate::vehicles::spawn_rules::car_roll;

use super::config::VehiclePartsConfig;

/// One item a salvage gives.
#[derive(Clone, Debug, PartialEq)]
pub struct SalvagedItem {
    pub item: String,
    pub count: u32,
}

/// What stripping one wreck gives and how long it takes.
#[derive(Clone, Debug, PartialEq)]
pub struct SalvagePlan {
    pub seconds: f32,
    pub items: Vec<SalvagedItem>,
}

/// Seconds to strip a wreck. The Mechanics skill speeds it up, down to a floor.
pub fn salvage_seconds(cfg: &VehiclePartsConfig, mechanics_level: u32) -> f32 {
    let s = &cfg.salvage;
    let speedup = (mechanics_level as f32 * s.mechanics_speedup_per_level).min(s.max_speedup);
    (s.base_seconds * (1.0 - speedup)).max(s.min_seconds)
}

/// The items a wreck gives: one deterministic roll per drop, so the same wreck always
/// gives the same parts.
pub fn salvage_loot(seed: i32, car_id: &str, cfg: &VehiclePartsConfig) -> Vec<SalvagedItem> {
    let mut items = Vec::new();
    for (i, drop) in cfg.salvage.drops.iter().enumerate() {
        let roll = car_roll(seed, car_id, 7000 + i as i32);
        if roll >= drop.chance as f64 {
            continue;
        }
        let span = drop.max.saturating_sub(drop.min);
        let count = if span == 0 {
            drop.min
        } else {
            drop.min + (car_roll(seed, car_id, 8000 + i as i32) * f64::from(span + 1)) as u32
        };
        if count > 0 {
            items.push(SalvagedItem {
                item: drop.item.clone(),
                count,
            });
        }
    }
    items
}

/// The full salvage plan for one wreck.
pub fn salvage_plan(
    seed: i32,
    car_id: &str,
    mechanics_level: u32,
    cfg: &VehiclePartsConfig,
) -> SalvagePlan {
    SalvagePlan {
        seconds: salvage_seconds(cfg, mechanics_level),
        items: salvage_loot(seed, car_id, cfg),
    }
}

/// What one tick of a held salvage did.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SalvageTick {
    /// Nothing held and nothing to cancel.
    Idle,
    /// Still holding E: progress 0..1.
    Held(f32),
    /// The hold reached the needed time.
    Completed,
    /// E was let go before the hold finished.
    Cancelled,
}

/// A held-E salvage timer. The game creates one when the player starts stripping a wreck
/// and ticks it each frame with whether E is still held.
#[derive(Clone, Debug, PartialEq)]
pub struct SalvageHold {
    car_id: String,
    elapsed: f32,
}

impl SalvageHold {
    pub fn new(car_id: impl Into<String>) -> Self {
        Self {
            car_id: car_id.into(),
            elapsed: 0.0,
        }
    }

    pub fn car_id(&self) -> &str {
        &self.car_id
    }

    pub fn elapsed(&self) -> f32 {
        self.elapsed
    }

    /// Progress 0..1 for the given needed time.
    pub fn progress(&self, needed: f32) -> f32 {
        if needed <= 0.0 {
            1.0
        } else {
            (self.elapsed / needed).clamp(0.0, 1.0)
        }
    }

    /// Advances by `dt` while `held`. Releases reset the timer.
    pub fn tick(&mut self, dt: f32, held: bool, needed: f32) -> SalvageTick {
        if !held {
            let started = self.elapsed > 0.0;
            self.elapsed = 0.0;
            return if started {
                SalvageTick::Cancelled
            } else {
                SalvageTick::Idle
            };
        }
        self.elapsed = (self.elapsed + dt.max(0.0)).min(needed.max(0.0));
        if self.elapsed >= needed {
            SalvageTick::Completed
        } else {
            SalvageTick::Held(self.progress(needed))
        }
    }
}
