//! Motorbike save section (V1): the `bikes` key in `systems.extra`.

use serde_json::Value;

/// Key in `systems.extra`.
pub const KEY: &str = "bikes";

/// The save value for every bike.
pub fn to_extra(bikes: &game::Bikes) -> Value {
    bikes.to_save()
}

/// Restores bikes from a save value (an old save has none and keeps the spawns).
pub fn restore(bikes: &mut game::Bikes, extra: Option<&Value>) {
    if let Some(v) = extra {
        bikes.from_save(v);
    }
}
