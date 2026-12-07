//! Test poses and the scripted runs (R51-06b): `--horse=tame` (approach, feed, walk away) and
//! `--horse=home` (walk the camp's real gate). The runs decide WHAT the player does; the driver
//! (`script_input`) turns that into real key holds, presses and mouse turns through `engine::Input`,
//! so the normal player code moves the player (real speed, crouch, collisions, E handling).
//! Only the start placement teleports the player (`place_pose`, `start_home`).

use engine::Input;
use game::horses::{HorseCoat, HorseMode, TamedHorse};
use game::items::Inventory;
use glam::{Vec2, Vec3};
use world::CampLayoutConfigData;

use super::{TestPose, flat_dist, nearest_wild};
use crate::app::state::{ActorsState, PlaySide, UiState};
use crate::horse_view::HorseSim;

mod consts;
mod helpers;
mod home_route;
mod input;
mod place;
mod plan;
mod report;
mod update;
mod tame_run;

pub use consts::{
    FOOD_NEEDED, FOLLOW_NEED_M, HOME_LIMIT_S, HOME_NEAR_M, HOME_START_OUTSIDE_M, PASS_MAX_S, PASS_MIN_S, POSE_DIST_M,
    RUN_LIMIT_S, START_APPLES, STAND_M,
};
use consts::{MOUSE_SENSITIVITY, SIDE_M, SPEED_WINDOW_S, TEST_TAMED_ID, TURN_GAIN, TURN_MAX_PX, WAYPOINT_REACH_M};
pub use game::yaw_facing;
pub use helpers::food_count;
use helpers::box_dist;
pub use home_route::{home_route, start_home};
pub use input::{aim_input, script_input};
pub use place::place_pose;
pub use plan::{Plan, RunKind, RunPhase};
pub use tame_run::TameRun;
