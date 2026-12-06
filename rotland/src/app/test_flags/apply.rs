//! Startup application of the dev test flags, run once after the world is initialized.

use engine::Gpu;

use crate::app::metro_flags::yaw_facing;
use super::wild_spawn::apply_wild_spawn;
use crate::app::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::horse_ride::picture::{CamSide, RidePicture};
use game::horses::danger::HorseHealth;
use game::horses::{HorseCoat, HorseMode, TamedHorse};
use game::horses::ride::Gait;
use glam::{Vec2, Vec3};

use super::boat::{boat_flag_pose, BoatFlag};
use super::camp_pose::apply_camp_pose;
use super::gear::{apply_gunsmith_town, apply_team, apply_wear_and_mods, equip_test_weapon};
use super::horse::{horse_flag_pose, test_pose, HorseCam, HorseFlag, HorseFlagPose, HorseGait, HorseWeapon};
use super::metro_tp::apply_metro_tp;
use super::subway::apply_subway_flags;
use super::tunnel::apply_tunnel_flags;
use super::tp::{
    apply_biome_tp, apply_bridge_tp, apply_river_tp, apply_tp_rescue, apply_town_tp,
    apply_trailhead_tp, teleport_player_and_stream,
};

mod boat_tp;
mod care;
mod danger;
mod horse_tp;
mod noise;
mod startup;

pub use startup::apply_startup;
pub(super) use danger::fight_weapon_id;
use boat_tp::apply_boat_tp;
use care::apply_care_scene;
use danger::{apply_danger_pictures, ride_picture_for};
use horse_tp::apply_horse_tp;
use noise::apply_noise_demo;
