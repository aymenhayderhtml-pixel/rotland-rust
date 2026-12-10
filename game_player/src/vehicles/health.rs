//! The car's (and bike's) hit points and its five wear parts (V3).
//!
//! Overall health still decides when a vehicle is a wreck; the parts add the finer damage:
//! a low engine, a dead battery, flat tires, a leaking tank and a bent chassis.

use game_core::items::Inventory;
use serde_json::Value;

use crate::vehicles::parts::{
    DriveEffects, PartKind, PartRepair, PartStatus, VehicleParts, drive_effects,
};

/// The car's hit points (port of scripts/Vehicles/CarHealth.cs), plus its wear parts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarHealth {
    pub(crate) max: f32,
    pub(crate) current: f32,
    parts: VehicleParts,
}

impl CarHealth {
    pub fn new(max: f32) -> Self {
        Self {
            max,
            current: max,
            parts: VehicleParts::new(),
        }
    }

    pub fn max(&self) -> f32 {
        self.max
    }

    pub fn current(&self) -> f32 {
        self.current
    }

    pub fn is_wrecked(&self) -> bool {
        self.current <= 0.0
    }

    pub fn fraction(&self) -> f32 {
        if self.max <= 0.0 {
            0.0
        } else {
            self.current / self.max
        }
    }

    pub fn damage(&mut self, amount: f32) {
        if amount > 0.0 {
            self.current = (self.current - amount).max(0.0);
            // The same hit also wears the parts (chassis plus one other).
            if self.max > 0.0 {
                self.parts.damage_spread(amount / self.max);
            }
        }
    }

    pub fn set(&mut self, value: f32) {
        self.current = value.clamp(0.0, self.max);
    }

    /// Changes the maximum HP (armor plates) keeping the damage taken the same.
    /// A wrecked car stays wrecked: fitting armor never revives it.
    pub fn set_max(&mut self, max: f32) {
        let max = max.max(1.0);
        if (max - self.max).abs() < 0.01 {
            return;
        }
        let was_wrecked = self.current <= 0.0;
        let damage = (self.max - self.current).max(0.0);
        self.max = max;
        self.current = if was_wrecked {
            0.0
        } else {
            (max - damage).clamp(0.0, max)
        };
    }

    pub fn repair(&mut self, amount: f32) -> f32 {
        if amount <= 0.0 {
            return 0.0;
        }
        let before = self.current;
        self.current = (self.current + amount).min(self.max);
        let restored = self.current - before;
        if self.max > 0.0 {
            self.parts.repair_worst(restored / self.max);
        }
        restored
    }

    /// The five wear parts (engine, battery, tires, fuel tank, chassis).
    pub fn parts(&self) -> &VehicleParts {
        &self.parts
    }

    /// What the part health does to driving.
    pub fn drive_effects(&self) -> DriveEffects {
        drive_effects(&self.parts)
    }

    /// False when the battery is dead: the engine will not start.
    pub fn can_start(&self) -> bool {
        self.drive_effects().can_start
    }

    /// One row per part for the inspect panel.
    pub fn part_statuses(&self) -> Vec<PartStatus> {
        self.parts.statuses()
    }

    /// Uses a part item from the bag on one part.
    pub fn use_part_item(
        &mut self,
        kind: PartKind,
        inventory: &mut Inventory,
    ) -> Option<PartRepair> {
        self.parts.use_item(kind, inventory)
    }

    /// The parts as a save value (stored with the vehicle).
    pub fn parts_to_save(&self) -> Value {
        self.parts.to_save()
    }

    /// Restores parts from a save value; old saves without parts stay like new.
    pub fn parts_from_save(&mut self, value: &Value) {
        self.parts.from_save(value);
    }
}
