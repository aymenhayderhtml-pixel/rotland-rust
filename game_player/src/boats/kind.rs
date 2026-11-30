//! Which kind of boat a boat is. The id of a boat says it: the motor boat has the id `MOTOR_BOAT_ID`.

use serde::{Deserialize, Serialize};

/// The id of the one motor boat in `BoatWorld.boats`.
pub const MOTOR_BOAT_ID: &str = "motor";

/// Rowing boats (including the river boat) or the motor boat.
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
