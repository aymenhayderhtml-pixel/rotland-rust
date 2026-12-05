//! Rowing boats and the motor boat on the lake: tuning, motion, getting in and out, and saves.

pub mod camera;
pub mod config;
pub mod hold;
pub mod hull_lid;
pub mod kind;
pub mod motion;
pub mod motor_config;
pub mod motor_damage;
pub mod motor_motion;
pub mod motor_noise;
pub mod motor_repair;
pub mod motor_state;
pub mod river_config;
pub mod river_motion;
pub mod save;
pub mod seat;
pub mod weapon_rule;

pub use camera::chase_camera;
pub use config::{BoatConfig, ZombieWade};
pub use hull_lid::HullShape;
pub use kind::{BoatKind, MOTOR_BOAT_ID, RIVER_BOAT_ID, is_river};
pub use river_config::RiverBoatConfig;
pub use river_motion::{river_hull_fits, river_step};
pub use motion::{Boat, BoatControls, StepEvent, dock_spot_side_m, float_y, hull_hits_dock, step};
pub use motor_config::{MotorConfig, RepairItem};
pub use motor_damage::{apply_damage, bump_damage, zombie_damage};
pub use motor_motion::{MotorStep, motor_step};
pub use motor_noise::motor_noise;
pub use motor_repair::{repair_cost, try_repair};
pub use motor_state::MotorState;
pub use save::{
    BoatRecord, BoatSave, motor_from_record, motor_record, restore, restore_motor, to_json,
    to_json_with_motor,
};
pub use seat::{GetOutSpot, can_get_in, distance_to_hull, dock_spots, get_out_spot};
pub use weapon_rule::weapon_allowed_in_boat;
