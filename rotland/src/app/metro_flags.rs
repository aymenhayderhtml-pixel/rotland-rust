//! Poses for the `--metro=<spot>` test flags: where the player stands, which way it faces and,
//! for `top`, the camera pitch and spring length. Pure maths; `test_flags.rs` applies them.
//! Facing rule (AGENTS.md): yaw forward = (-sin yaw, -cos yaw), so yaw = atan2(-dx, -dz).

use glam::{Vec2, Vec3Swizzles};

use world::metro::{
    MetroStreet, MetroWorld, TowerSpot, TowerStyle, camp_sites, car_wall_sites,
};

use super::metro_flags_r41::{army_pose, crows_pose, herd_pose};
use super::metro_flags_r42::r42_pose;
use super::metro_flags_r43::r43_pose;
use super::metro_flags_r44::r44_pose;
use super::metro_flags_r45::r45_pose;
use super::metro_flags_r46a::r46a_pose;
use super::metro_flags_r46b::r46b_pose;
use super::metro_flags_r47::r47_pose;

/// Edge spot: metres inside the first avenue entrance. // new: DECISIONS 2026-11-26
const EDGE_INSET_M: f32 = 10.0;
/// Highway spot: metres back along the highway from its city end (inside the jam, skyline ahead). // new: DECISIONS 2026-11-26
const HIGHWAY_BACK_M: f32 = 350.0;
/// Highway spot: metres in from the highway's outer edge (on the shoulder, clear of the lanes). // new: DECISIONS 2026-11-26
const SHOULDER_IN_M: f32 = 1.0;
/// Top spot: camera height above the city ground in metres (above the ~160 m landmarks). // new: DECISIONS 2026-11-26
const TOP_HEIGHT_M: f32 = 260.0;
/// Top spot: how far the camera looks down, in degrees. // new: DECISIONS 2026-11-26
const TOP_PITCH_DEG: f32 = 60.0;
/// Landmark spot: metres from the landmark base along the nearest avenue. // new: DECISIONS 2026-11-26
const LANDMARK_VIEW_DIST_M: f32 = 60.0;
/// Leaning spot: metres from the leaning tower base along the nearest avenue. // new: DECISIONS 2026-11-26
const LEANING_VIEW_DIST_M: f32 = 40.0;
/// Fallen spot: metres from the fallen section centre along its street. // new: DECISIONS 2026-11-26
const FALLEN_VIEW_DIST_M: f32 = 55.0;
/// Burnt spot: metres from the burnt block centre on the nearest street. // new: DECISIONS 2026-11-26
const BURNT_VIEW_DIST_M: f32 = 35.0;
/// Carwall spot: metres before the first car wall on its street. // new: DECISIONS 2026-11-26
const CARWALL_VIEW_DIST_M: f32 = 12.0;
/// Camp spot: metres off the rooftop camp centre on the roof. // new: DECISIONS 2026-11-26
const CAMP_VIEW_OFFSET_M: f32 = 6.0;
/// Landmark aim share of total tower height so the crown sits in the upper view. // new: DECISIONS 2026-11-26
const LANDMARK_AIM_SHARE: f32 = 0.85;
/// Landmark spot: default third-person camera spring length in metres. // new: DECISIONS 2026-11-26
const LANDMARK_SPRING_M: f32 = 4.0;
/// Style spot: metres in front of the tower's facade on its front street. // new: DECISIONS 2026-11-26
const STYLE_STREET_DIST_M: f32 = 12.0;

mod geometry;
mod pose;
mod spot;
mod towers;

pub use game::yaw_facing;
pub use geometry::{
    core_pose, edge_pose, highway_pose, nearest_avenue, top_pose, tower_front_dir,
    town_view_pose, MetroPose, TopView,
};
pub use pose::metro_pose;
pub use spot::MetroSpot;
pub use towers::{landmark_pose, lobby_pose, nearest_tower_of_style, style_pose};
use geometry::nearest_street;
use towers::point_on_segment_at_dist;
#[cfg(test)]
#[path = "metro_flags_tests.rs"]
mod tests;
