//! Riding the passenger train (R101): the timetable step, boarding at a station, clearing the
//! track and seating the player on the carriage. The running rules live in `game_player::train`.

mod board;
mod events;
mod pose;
mod turret;

pub use board::TrainPicker;

use game::train::{TrainConfig, TrainState};
use world::WorldGenerator;

use crate::app::state::{ActorsState, PlaySide, WorldState};

/// The one train in the world.
pub const TRAIN_ID: &str = "main";

/// The moving train and the things a ride leaves behind.
pub struct TrainWorld {
    pub state: TrainState,
    pub cfg: TrainConfig,
    pub picker: Option<TrainPicker>,
    /// Zombies spawned for a track block (alive ids).
    pub block_zombies: Vec<u64>,
    /// Zombies that climbed on (alive ids).
    pub climb_zombies: Vec<u64>,
    /// A wreck on the track: its distance along the line.
    pub wreck_s: Option<f32>,
    /// Last station the player was near, so the boarding hint shows once.
    pub near_station: Option<usize>,
    /// Seconds until the gun turret car may fire again (QF, not saved).
    pub turret_cool: f32,
}

impl TrainWorld {
    /// A new or restored train. A missing save value starts the train at station 0.
    pub fn new(world_gen: &WorldGenerator, saved: Option<&serde_json::Value>, seed: u64) -> Self {
        let cfg = TrainConfig::load().unwrap_or_else(|e| {
            log::warn!("{e}");
            TrainConfig::embedded()
        });
        let state = game::train::restore(saved, world_gen.rail(), &cfg, seed);
        Self {
            state,
            cfg,
            picker: None,
            block_zombies: Vec::new(),
            climb_zombies: Vec::new(),
            wreck_s: None,
            near_station: None,
            turret_cool: 0.0,
        }
    }

    /// True while the player rides.
    pub fn riding(&self) -> bool {
        self.state.is_riding()
    }
}

/// One frame of the train. Runs even when nobody rides (the timetable keeps going).
pub fn step_frame(
    dt: f32,
    input: &engine::Input,
    interact: winit::keyboard::KeyCode,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
) {
    let Some(wgen) = world.world_gen.clone() else {
        return;
    };
    if wgen.rail().is_empty() {
        return;
    }
    let Some(mut train) = actors.train.take() else {
        return;
    };
    board::step(input, interact, world, actors, play, &mut train, &wgen);
    let events = train.state.step(dt, wgen.rail(), &train.cfg);
    for event in events {
        events::apply(event, world, actors, play, &mut train, &wgen);
    }
    events::check_cleared(input, interact, world, actors, play, &mut train);
    turret::step(dt, actors, &mut train, &wgen);
    pose::seat(world, actors, &train);
    actors.train = Some(train);
}

/// Where the carriage rear platform is at the current train distance.
pub fn seat_track_distance(train: &TrainWorld) -> f32 {
    train.state.distance - train.cfg.car_spacing_m + train.cfg.car_seat_along_m
}

/// A short HUD line while riding (the stop picked and the next stop).
pub fn ride_line(train: &TrainWorld, wgen: &WorldGenerator) -> Option<String> {
    let ride = train.state.ride?;
    let dest = wgen.rail().stations().get(ride.destination)?.name.clone();
    let next = train.state.next_stop_name(wgen.rail()).unwrap_or("").to_string();
    Some(format!("Train to {dest}  ·  next stop {next}"))
}

/// The prompt while a block waits: what to clear.
pub fn block_line(train: &TrainWorld) -> Option<&'static str> {
    if train.state.phase != game::train::TrainPhase::Blocked {
        return None;
    }
    Some(if train.wreck_s.is_some() {
        "A wreck blocks the track. Press E to clear it."
    } else {
        "Zombies block the track. Clear them."
    })
}
