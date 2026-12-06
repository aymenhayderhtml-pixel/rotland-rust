//! Two-bone foot placement IK, hip drop, and ground-slope foot alignment.
//!
//! Converts world-space ground hits to model space, smooths vertical offsets,
//! hip drop, and surface normals exponentially, drops the hips so the lower
//! foot can reach, and solves both leg chains with [`crate::ik::solve_two_bone_ik`].

use std::sync::OnceLock;

use glam::{Mat4, Quat, Vec3};
use serde::{Deserialize, Serialize};

use crate::ik::{forward_kinematics, solve_two_bone_ik};
use crate::pose_buffer::LocalTransform;

const TELEPORT_DIST_SQ: f32 = 4.0; // new: DECISIONS 2026-11-23
const MIN_RUN_SPAN: f32 = 2.0; // new: DECISIONS 2026-11-23
const WEIGHT_EPS: f32 = 1e-4; // new: DECISIONS 2026-11-23
const POS_EPS: f32 = 1e-5; // new: DECISIONS 2026-11-23
const POS_EPS_SQ: f32 = 1e-10; // new: DECISIONS 2026-11-23
const DIR_EPS_SQ: f32 = 1e-8; // new: DECISIONS 2026-11-23
const NORMAL_EPS: f32 = 1e-5; // new: DECISIONS 2026-11-23
const NORMAL_EPS_SQ: f32 = 1e-10; // new: DECISIONS 2026-11-23
const QUAT_EPS: f32 = 1e-5; // new: DECISIONS 2026-11-23
const DET_EPS: f32 = 1e-6; // new: DECISIONS 2026-11-23
const MIN_BONE_LEN: f32 = 1e-3; // new: DECISIONS 2026-11-23
const KNEE_POLE_DIR: Vec3 = Vec3::NEG_Z; // new: DECISIONS 2026-11-23

mod apply;
mod config;
mod joints;
mod smoothing;
mod solve;
mod state;

pub use config::FootIkConfig;
pub use joints::{FootJoints, GroundHit, LegJoints};
pub use state::FootIkState;
use smoothing::{clamp_normal_tilt, exp_alpha, normalize_or_up, smooth_normal, LegTarget, SmoothedFoot};
use solve::{find_any, hit_to_model, solve_leg};
