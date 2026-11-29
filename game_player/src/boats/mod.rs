//! Rowing boats on the lake: tuning, motion, getting in and out, and saves.

pub mod config;
pub mod motion;
pub mod save;
pub mod seat;

pub use config::{BoatConfig, ZombieWade};
pub use motion::{Boat, BoatControls, StepEvent, float_y, hull_hits_dock, step};
pub use save::{BoatRecord, BoatSave, restore, to_json};
pub use seat::{GetOutSpot, can_get_in, distance_to_hull, dock_spots, get_out_spot};
