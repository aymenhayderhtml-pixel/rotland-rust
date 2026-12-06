//! Directional lower-body locomotion, turn-in-place stepping and procedural body lean.
//!
//! Blends backward, strafe and on-the-spot turn clips over the base locomotion lower body
//! while leaving straight-forward movement and upper-body weapon poses untouched.

use std::collections::HashMap;
use std::f32::consts::{E, PI, TAU};
use std::sync::OnceLock;

use engine::anim::Rig;
use glam::{Quat, Vec2, Vec3};
use pack::Clip;
use serde::Deserialize;

use crate::blend::WALK_BLEND;
use crate::pose_buffer::{LocalTransform, blend_pose_masked};

const WEIGHT_EPSILON: f32 = 1e-4; // new: DECISIONS 2026-11-23
const DIR_EPSILON: f32 = 1e-6; // new: DECISIONS 2026-11-23
const LEAN_EPSILON_RAD: f32 = 1e-4; // new: DECISIONS 2026-11-23
const MIN_TEMPO_SCALE: f32 = 0.1; // new: DECISIONS 2026-11-23
const TURN_FULL_RATE_MULT: f32 = 2.0; // new: DECISIONS 2026-11-23
const RECENT_SPEED_RATE: f32 = 3.0; // new: DECISIONS 2026-11-23
const HIPS_LEAN_SHARE: f32 = 0.20; // new: DECISIONS 2026-11-23
const SPINE_LEAN_SHARE: f32 = 0.40; // new: DECISIONS 2026-11-23
const CHEST_LEAN_SHARE: f32 = 0.40; // new: DECISIONS 2026-11-23

mod blend_list;
mod config;
mod direction;
mod joints;
mod lean;
mod legs;
mod state;

pub use config::MotionConfig;
pub use direction::{direction_weights, local_velocity, DirectionWeights};
pub use joints::{MotionClips, MotionJoints};
pub use state::MotionState;
use blend_list::ClipBlendList;
use direction::{exp_alpha, wrap_angle};
pub(crate) use joints::{ClipSlots, LegSampleParams};
