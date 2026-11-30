//! Which kind of boat a boat is. The id of a boat says it: the motor boat has the id `MOTOR_BOAT_ID`,
//! the river boat the id `RIVER_BOAT_ID`. The river boat is a rowing boat (`BoatKind::of` gives Rowing);
//! `is_river` tells it apart from the lake rowing boats.

use serde::{Deserialize, Serialize};

/// The id of the one motor boat in `BoatWorld.boats`.
pub const MOTOR_BOAT_ID: &str = "motor";
/// The id of the one free rowing boat on the river stretch (R50-08).
pub const RIVER_BOAT_ID: &str = "river";

/// Rowing boats (the lake's and the river's) or the motor boat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BoatKind {
    #[default]
    Rowing,
    Motor,
}

impl BoatKind {
    /// The kind of the boat with this id. Only the motor boat id is `Motor`.
    pub fn of(id: &str) -> Self {
        if id == MOTOR_BOAT_ID {
            BoatKind::Motor
        } else {
            BoatKind::Rowing
        }
    }
}

/// True for the river boat's id (a rowing boat on the river, not on the lake).
pub fn is_river(id: &str) -> bool {
    id == RIVER_BOAT_ID
}
