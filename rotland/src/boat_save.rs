//! Saves the rowing boats under `systems.extra["boats"]`: where each boat was left.
//! Loading goes through `BoatWorld::new`, which reads the same value (missing = dock spots).

use serde_json::Value;

use super::boat_world::BoatWorld;

/// The key in `systems.extra`.
pub const KEY: &str = "boats";

/// The save value for the current boats, with the motor boat's repair, fuel, health and found state.
pub fn to_extra(world: &BoatWorld) -> Value {
    game::boats::to_json_with_motor(&world.boats, &world.motor)
}
