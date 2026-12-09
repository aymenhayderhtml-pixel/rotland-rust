//! Medical conditions (bleeding, fracture, infection, food poisoning), their causes and cures.

mod config;
mod state;

#[cfg(test)]
mod tests;

pub use config::{
    BleedingConfig, CureDef, FoodPoisoningConfig, FractureConfig, InfectionConfig, MedicalConfig,
};
pub use state::{
    ActiveCondition, ConditionKind, CureOutcome, MedicalEvent, MedicalState, MedicalTick,
};
