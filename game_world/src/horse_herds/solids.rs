//! Wild horses against solid props (R52-05): each frame's move is walked by the same capsule mover
//! the tamed horse uses, in short sub-steps, so trees, rocks, fences and cars stop a horse (a thin
//! rail included). Ground height is never set here: the caller does that.

use std::f32::consts::FRAC_PI_2;

use glam::{Vec2, Vec3};
use physics::{CharacterMover, PhysicsWorld};
use serde::{Deserialize, Serialize};

use super::WildHorse;
use super::motion::face_direction;

/// Tuning for horses against solids, from `data/horse_solids.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SolidsConfig {
    /// Longest move per collision check, in metres.
    pub sub_step_m: f32,
    /// Share of the wished move below which a horse counts as stuck.
    pub stuck_fraction: f32,
    /// Seconds a stuck horse walks away from its wish.
    pub stuck_steer_sec: f32,
}

impl Default for SolidsConfig {
    fn default() -> Self {
        Self {
            // data: horse_solids.json subStepM
            sub_step_m: 0.25,
            // data: horse_solids.json stuckFraction
            stuck_fraction: 0.5,
            // data: horse_solids.json stuckSteerSec
            stuck_steer_sec: 1.0,
        }
    }
}

impl SolidsConfig {
    /// Loads `data/horse_solids.json`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::try_repo_path("data/horse_solids.json")
            .map_err(|e| format!("data/horse_solids.json: {e}"))?;
        let json = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        let cfg: Self = serde_json::from_str(&json)
            .map_err(|e| format!("failed to parse {}: {e}", path.display()))?;
        if cfg.sub_step_m <= 0.0 || !(0.0..=1.0).contains(&cfg.stuck_fraction) || cfg.stuck_steer_sec < 0.0 {
            return Err("horse_solids.json has invalid values".to_string());
        }
        Ok(cfg)
    }
}

/// Result of one frame's solid move: the new planar position and whether the horse was stuck.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct SolidMove {
    pub(super) xz: Vec2,
    pub(super) stuck: bool,
}

/// Rotates a planar vector by `angle` radians (x, z plane).
fn rotate_xz(v: Vec2, angle: f32) -> Vec2 {
    let (s, c) = angle.sin_cos();
    Vec2::new(v.x * c - v.y * s, v.x * s + v.y * c)
}

/// Walks a planar wish from `from` through the solids of `physics` for one frame.
///
/// `wish` is the flat displacement the AI asked for this frame. When `turn_sign` is `Some`, the
/// horse is stuck and walks 90 degrees away from its wish instead (the sign picks the side).
/// The move is split into sub-steps of at most `sub_step_m`, each one a capsule sweep with `body`.
/// A move that ends on a `blocked` spot (water, buildings) is undone and counts as stuck.
#[allow(clippy::too_many_arguments)]
pub(super) fn move_through_solids(
    physics: &PhysicsWorld,
    body: &CharacterMover,
    y: f32,
    from: Vec2,
    wish: Vec2,
    dt: f32,
    turn_sign: Option<f32>,
    cfg: &SolidsConfig,
    blocked: &dyn Fn(f32, f32) -> bool,
) -> SolidMove {
    let wish = turn_sign.map_or(wish, |s| rotate_xz(wish, FRAC_PI_2 * s));
    let len = wish.length();
    if len <= 1e-5 || dt <= 0.0 {
        return SolidMove { xz: from, stuck: false };
    }
    let substeps = (len / cfg.sub_step_m).ceil().max(1.0) as u32;
    let sub_dt = dt / substeps as f32;
    let per_step = wish / substeps as f32;
    let velocity = Vec3::new(per_step.x, 0.0, per_step.y) / sub_dt;
    let mut pos = Vec3::new(from.x, y, from.y);
    for _ in 0..substeps {
        pos = body.move_and_slide(physics, pos, velocity, sub_dt).position;
        pos.y = y;
    }
    let end = Vec2::new(pos.x, pos.z);
    if blocked(end.x, end.y) {
        return SolidMove { xz: from, stuck: true };
    }
    let stuck = (end - from).length() < cfg.stuck_fraction * len;
    SolidMove { xz: end, stuck }
}

/// One herd horse's frame through the solids. `planned` and `planned_yaw` come from the AI step
/// (`planned` is only used when `moved`). While a stuck timer runs the horse walks away from its
/// wish. Returns the new position (ground height set), the new yaw and whether it was stuck.
#[allow(clippy::too_many_arguments)]
pub(super) fn solid_step(
    h: &mut WildHorse,
    planned: Vec3,
    planned_yaw: f32,
    moved: bool,
    dt: f32,
    ground: &dyn Fn(f32, f32) -> f32,
    blocked: &dyn Fn(f32, f32) -> bool,
    physics: &PhysicsWorld,
    body: &CharacterMover,
    cfg: &SolidsConfig,
) -> (Vec3, f32, bool) {
    if !moved {
        return (planned, planned_yaw, false);
    }
    let from = h.position;
    let from_xz = Vec2::new(from.x, from.z);
    let wish = Vec2::new(planned.x - from.x, planned.z - from.z);
    let turn = (h.solid_stuck_sec > 0.0).then_some(h.ai.steer_sign);
    h.solid_stuck_sec = (h.solid_stuck_sec - dt).max(0.0);
    let mv = move_through_solids(physics, body, from.y, from_xz, wish, dt, turn, cfg, blocked);
    if mv.stuck {
        h.solid_stuck_sec = cfg.stuck_steer_sec;
    }
    let xz = mv.xz;
    let pos = Vec3::new(xz.x, ground(xz.x, xz.y), xz.y);
    let yaw = if turn.is_some() && (xz - from_xz).length_squared() > 1e-8 {
        face_direction(Vec3::new(xz.x - from_xz.x, 0.0, xz.y - from_xz.y))
    } else {
        planned_yaw
    };
    (pos, yaw, mv.stuck)
}
