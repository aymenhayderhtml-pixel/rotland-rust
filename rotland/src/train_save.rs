//! The train in the save file under `systems.extra["train"]` (distance, stop and destination).
//! An old save has no key and loads a fresh train at station 0.

use serde_json::Value;

use crate::train_play::TrainWorld;

/// The key in `systems.extra` (same as `game::train::SAVE_KEY`).
pub const KEY: &str = game::train::SAVE_KEY;

/// The save value for the current train.
pub fn to_extra(train: &TrainWorld) -> Value {
    game::train::to_extra(&train.state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn train_save_key_and_round_trip_shape() {
        assert_eq!(KEY, "train");
        let value = game::train::to_extra(&game::train::TrainState::new(3, &game::train::TrainConfig::embedded()));
        assert!(value.get("distance").is_some());
        assert!(value.get("nextStation").is_some());
        assert!(game::train::restore(None, &world::RailLine::empty(), &game::train::TrainConfig::embedded(), 3)
            .distance
            .abs()
            < 1e-6);
    }
}
