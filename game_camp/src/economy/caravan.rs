//! Caravans (R95): food moves from a town with surplus to a town short of its target.
//! Pure rules. The numbers come from data/living_world.json (see living_world.rs).

use serde::{Deserialize, Serialize};

/// One trade route in data/living_world.json (and data/day_sim.json).
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaravanRoute {
    pub from: String,
    pub to: String,
    /// Days on the road. Food lands in `to` this many days after leaving `from`.
    pub travel_days: u32,
}

/// Caravan settings: the trip cap and the routes.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaravanConfig {
    pub max_units_per_trip: u32,
    pub routes: Vec<CaravanRoute>,
}

impl CaravanConfig {
    /// Checks the cap and every route. Town ids are checked by the caller.
    pub fn validate(&self) -> Result<(), String> {
        if self.max_units_per_trip == 0 {
            return Err("caravans.maxUnitsPerTrip must be at least 1".to_string());
        }
        for route in &self.routes {
            if route.from == route.to {
                return Err(format!("caravan route '{}' goes to itself", route.from));
            }
            if route.travel_days == 0 {
                return Err(format!("caravan route {} -> {} needs travelDays of 1 or more", route.from, route.to));
            }
        }
        Ok(())
    }
}

/// A caravan on the road. Its food already left `from`; it lands in `to` on `arrives_day`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaravanTrip {
    pub from: String,
    pub to: String,
    pub units: u32,
    pub arrives_day: i32,
}

/// Food above a town's target (0 when at or below it).
pub fn surplus(food: u32, target: u32) -> u32 {
    food.saturating_sub(target)
}

/// Food a town is short of its target (0 when at or above it).
pub fn deficit(food: u32, target: u32) -> u32 {
    target.saturating_sub(food)
}

/// Units one trip carries: the cap, the source surplus and the destination deficit, whichever is least.
/// 0 means no trip.
pub fn trip_units(max_units: u32, source_surplus: u32, dest_deficit: u32) -> u32 {
    max_units.min(source_surplus).min(dest_deficit)
}
