//! The train in the save file (`systems.extra["train"]`). Old saves have no key and load a fresh train.

use serde_json::{json, Value};
use world::rail::RailLine;

use super::config::TrainConfig;
use super::state::{Ride, TrainPhase, TrainState};

/// The key in `systems.extra`.
pub const KEY: &str = "train";

/// The saved shape (kept short; a block in progress is cleared on load).
#[derive(Debug, Clone, PartialEq)]
pub struct TrainSave {
    pub distance: f32,
    pub next_station: usize,
    pub dwell_remaining: Option<f32>,
    pub destination: Option<usize>,
    pub rng: u64,
}

impl TrainSave {
    /// Reads the save value, or None for an old save with no train key.
    pub fn from_value(v: Option<&Value>) -> Option<Self> {
        let v = v?;
        Some(Self {
            distance: v.get("distance")?.as_f64()? as f32,
            next_station: v.get("nextStation")?.as_u64()? as usize,
            dwell_remaining: v.get("dwellRemaining").and_then(Value::as_f64).map(|x| x as f32),
            destination: v.get("destination").and_then(Value::as_u64).map(|x| x as usize),
            rng: v.get("rng").and_then(Value::as_u64).unwrap_or(1),
        })
    }

    /// The JSON written into the save.
    pub fn to_value(&self) -> Value {
        let mut map = json!({
            "distance": self.distance,
            "nextStation": self.next_station,
            "rng": self.rng,
        });
        if let Some(d) = self.dwell_remaining {
            map["dwellRemaining"] = json!(d);
        }
        if let Some(dest) = self.destination {
            map["destination"] = json!(dest);
        }
        map
    }
}

/// The current train as a save value.
pub fn to_extra(state: &TrainState) -> Value {
    let dwell_remaining = match state.phase {
        TrainPhase::Dwell { remaining, .. } => Some(remaining),
        _ => None,
    };
    TrainSave {
        distance: state.distance,
        next_station: state.next_station,
        dwell_remaining,
        destination: state.ride.map(|r| r.destination),
        rng: state.rng,
    }
    .to_value()
}

/// Restores the train. A missing or broken value gives a fresh train at station 0.
pub fn restore(v: Option<&Value>, line: &RailLine, cfg: &TrainConfig, seed: u64) -> TrainState {
    let Some(saved) = TrainSave::from_value(v) else {
        return TrainState::new(seed, cfg);
    };
    let mut state = TrainState::new(seed, cfg);
    if line.length() > 0.0 {
        state.distance = saved.distance.rem_euclid(line.length());
    }
    if saved.next_station < line.stations().len() {
        state.next_station = saved.next_station;
    }
    state.rng = saved.rng | 1;
    if let Some(remaining) = saved.dwell_remaining {
        let station = (saved.next_station + line.stations().len() - 1) % line.stations().len();
        state.phase = TrainPhase::Dwell { station, remaining };
    } else {
        state.phase = TrainPhase::Moving;
    }
    if let Some(dest) = saved.destination
        && dest < line.stations().len()
    {
        state.ride = Some(Ride { destination: dest, boarded_at: 0 });
    }
    state
}
