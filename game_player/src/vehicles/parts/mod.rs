//! Vehicle parts (V3): five wear parts on every car and bike, their effects and salvage.
//!
//! Parts live on the vehicle's [`CarHealth`](crate::vehicles::health::CarHealth) as health
//! fractions (0..1), so they save with the vehicle. All tuning is in `data/vehicle_parts.json`.

mod config;
mod effects;
mod salvage;
mod state;

#[cfg(test)]
mod tests;

pub use config::{
    BatteryTuning, ChassisTuning, EngineTuning, FuelTankTuning, SalvageDropDef, SalvageTuning,
    TireTuning, VehiclePartsConfig,
};
pub use effects::{DriveEffects, drive_effects, drive_effects_with};
pub use salvage::{
    SalvageHold, SalvagePlan, SalvageTick, SalvagedItem, salvage_loot, salvage_plan,
    salvage_seconds,
};
pub use state::{PART_COUNT, PartKind, PartRepair, PartStatus, VehicleParts};
