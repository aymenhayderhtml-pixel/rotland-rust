//! Pure far-zombie hysteresis, staggered tick schedule, kinematic movement, and wall checks.

use std::f32::consts::FRAC_1_SQRT_2;

use glam::Vec3;

use super::config::FarZombieConfig;
use crate::zombie::steering::{rotate_y, ARRIVE_DISTANCE};
use crate::zombie::water_rule::{water_step_allowed, ZombieWade};

/// Maximum horizontal displacement per substep so a large accumulated `dt` never tunnels a 1 m cell.
// new: DECISIONS 2026-12-06 (substep < 0.5 m prevents tunneling through 1 m grid walls)
const MAX_SUBSTEP_M: f32 = 0.45;
/// Diagonal probe angle around travel direction (45 deg) to prevent corner clipping.
// new: DECISIONS 2026-12-06 (45-deg shoulder probes keep body capsule clear of wall corners)
const SHOULDER_RAD: f32 = std::f32::consts::FRAC_PI_4;

/// Result of advancing a zombie's LOD schedule for the current frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FarStepDecision {
    /// Skipped this frame; `dt` was folded into `far_dt_acc`.
    Skip,
    /// Step this frame using `dt` (accumulated since last step).
    Step { dt: f32, is_far: bool },
}

/// Result of one kinematic far-zombie movement step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FarMoveOutput {
    pub position: Vec3,
    pub velocity: Vec3,
    pub on_floor: bool,
}

/// Updates the `far` flag with hysteresis (`None` distance keeps near mode).
pub fn update_far_flag(currently_far: bool, distance_m: Option<f32>, cfg: &FarZombieConfig) -> bool {
    let Some(d) = distance_m else {
        return false;
    };
    if currently_far {
        d >= cfg.exit_distance_m
    } else {
        d > cfg.enter_distance_m
    }
}

/// Returns the tick stride (`1` when near; `2..=4` by distance when far).
pub fn throttle_stride(distance_m: f32, is_far: bool, cfg: &FarZombieConfig) -> u32 {
    if !is_far {
        return 1;
    }
    if distance_m >= cfg.tier3_distance_m {
        cfg.tier3_stride
    } else if distance_m >= cfg.tier2_distance_m {
        cfg.tier2_stride
    } else {
        cfg.tier1_stride
    }
}

/// Deterministic staggered tick selector: spreads far zombies evenly across frames by `zombie_id`.
pub fn should_step_tick(frame_index: u64, zombie_id: u64, stride: u32) -> bool {
    if stride <= 1 {
        return true;
    }
    frame_index.wrapping_add(zombie_id).is_multiple_of(u64::from(stride))
}

/// Advances hysteresis and accumulated `dt`, returning whether to step this frame and with what `dt`.
/// Transitioning `far -> near` flushes any accumulated `far_dt_acc` immediately so no time is lost.
#[allow(clippy::too_many_arguments)]
pub fn advance_schedule(
    is_far: &mut bool,
    far_dt_acc: &mut f32,
    distance_m: Option<f32>,
    dt: f32,
    frame_index: u64,
    zombie_id: u64,
    force_step: bool,
    cfg: &FarZombieConfig,
) -> FarStepDecision {
    let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
    let now_far = update_far_flag(*is_far, distance_m, cfg);
    *is_far = now_far;
    *far_dt_acc += dt;

    if !now_far {
        let step_dt = *far_dt_acc;
        *far_dt_acc = 0.0;
        return FarStepDecision::Step {
            dt: step_dt,
            is_far: false,
        };
    }

    let stride = throttle_stride(distance_m.unwrap_or(0.0), true, cfg);
    if force_step || should_step_tick(frame_index, zombie_id, stride) {
        let step_dt = *far_dt_acc;
        *far_dt_acc = 0.0;
        FarStepDecision::Step {
            dt: step_dt,
            is_far: true,
        }
    } else {
        FarStepDecision::Skip
    }
}

/// Straight-line walk velocity for far brains (avoids Rapier feeler raycasts).
pub fn walk_direction_kinematic(
    from: Vec3,
    goal: Vec3,
    speed: f32,
    water: Option<&dyn Fn(Vec3) -> f32>,
) -> (Vec3, bool) {
    let to = Vec3::new(goal.x - from.x, 0.0, goal.z - from.z);
    let dist = to.length();
    if dist <= ARRIVE_DISTANCE {
        return (Vec3::ZERO, true);
    }
    let dir = to / dist;
    if let Some(depth) = water {
        let ahead = from + dir;
        if !water_step_allowed(depth(ahead), &ZombieWade::default()) {
            return (Vec3::ZERO, false);
        }
    }
    (dir * speed, false)
}

/// Moves a far zombie kinematically along `velocity_xz * dt`, checking blocked cells and snapping Y
/// to `terrain_height` when near the surface. Never steps into a blocked cell.
pub fn kinematic_step(
    pos: Vec3,
    velocity_xz: Vec3,
    dt: f32,
    cfg: &FarZombieConfig,
    is_blocked: &mut dyn FnMut(Vec3) -> bool,
    terrain_height: &dyn Fn(f32, f32) -> Option<f32>,
) -> FarMoveOutput {
    if !dt.is_finite() || dt <= 0.0 {
        return FarMoveOutput {
            position: pos,
            velocity: Vec3::ZERO,
            on_floor: true,
        };
    }
    let flat_vel = Vec3::new(velocity_xz.x, 0.0, velocity_xz.z);
    let total_delta = flat_vel * dt;
    let total_len = total_delta.length();
    let mut cur = pos;

    if total_len >= 1e-5 {
        let steps = ((total_len / MAX_SUBSTEP_M).ceil() as usize).max(1);
        let sub = total_delta / steps as f32;
        for _ in 0..steps {
            if step_clear(cur, cur + sub, cfg.body_radius_m, is_blocked) {
                cur += sub;
            } else if !try_axis_slide(&mut cur, sub, cfg.body_radius_m, is_blocked) {
                break;
            }
        }
    }

    if let Some(ty) = terrain_height(cur.x, cur.z)
        && (ty - pos.y).abs() <= cfg.max_terrain_snap_delta_m
    {
        cur.y = ty;
    }

    let actual_vel = Vec3::new((cur.x - pos.x) / dt, 0.0, (cur.z - pos.z) / dt);
    FarMoveOutput {
        position: cur,
        velocity: actual_vel,
        on_floor: true,
    }
}

fn try_axis_slide(
    cur: &mut Vec3,
    sub: Vec3,
    radius: f32,
    is_blocked: &mut dyn FnMut(Vec3) -> bool,
) -> bool {
    let sx = Vec3::new(sub.x, 0.0, 0.0);
    let sz = Vec3::new(0.0, 0.0, sub.z);
    let (first, second) = if sub.x.abs() >= sub.z.abs() {
        (sx, sz)
    } else {
        (sz, sx)
    };
    if first.length_squared() > 1e-8 && step_clear(*cur, *cur + first, radius, is_blocked) {
        *cur += first;
        return true;
    }
    if second.length_squared() > 1e-8 && step_clear(*cur, *cur + second, radius, is_blocked) {
        *cur += second;
        return true;
    }
    false
}

/// True when `to` and its forward/shoulder footprint probes are clear of blocked cells.
/// If `from` is already inside a blocked cell, any move whose center `to` is free is allowed so
/// the zombie can step back out.
fn step_clear(
    from: Vec3,
    to: Vec3,
    radius: f32,
    is_blocked: &mut dyn FnMut(Vec3) -> bool,
) -> bool {
    if is_blocked(to) {
        return false;
    }
    if is_blocked(from) {
        return true;
    }
    let dir = Vec3::new(to.x - from.x, 0.0, to.z - from.z);
    let len = dir.length();
    if len < 1e-5 {
        return true;
    }
    let unit = dir / len;
    if is_blocked(to + unit * radius) {
        return false;
    }
    let left = rotate_y(unit, SHOULDER_RAD);
    let right = rotate_y(unit, -SHOULDER_RAD);
    let diag_scale = radius * FRAC_1_SQRT_2.max(0.7);
    !is_blocked(to + left * diag_scale) && !is_blocked(to + right * diag_scale)
}
