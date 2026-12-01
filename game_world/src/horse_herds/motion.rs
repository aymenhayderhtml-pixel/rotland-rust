//! Horizontal movement, smooth turning, blocked-cell steering, and herd-mate separation.

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec3};

use super::{HerdStepConfig, WildHorse};

// new: DECISIONS 2026-12-01 (sub-step resolution when checking blocked cells)
const BLOCK_SUBSTEP_M: f32 = 0.4;
// new: DECISIONS 2026-12-01 (forward lookahead clearance beyond step endpoint)
const LOOKAHEAD_M: f32 = 0.5;
// new: DECISIONS 2026-12-01 (steering sweep angles in degrees to route around blocked spots)
const STEER_DEGS: [f32; 8] = [0.0, 25.0, 50.0, 75.0, 90.0, 115.0, 145.0, 175.0];
// new: DECISIONS 2026-12-01 (minimum dot product ~cos 60 deg before advancing forward during a turn)
const MIN_ALIGN_DOT: f32 = 0.5;

#[inline]
pub(super) fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// Godot yaw convention: forward = (-sin yaw, 0, -cos yaw).
#[inline]
pub(super) fn face_direction(dir: Vec3) -> f32 {
    (-dir.x).atan2(-dir.z)
}

#[inline]
fn forward_from_yaw(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

/// Rotates `yaw` toward `wanted` along the shortest arc around +/-PI, clamped by `max_delta` radians.
pub fn turn_towards(yaw: f32, wanted: f32, max_delta: f32) -> f32 {
    let diff = (wanted - yaw + PI).rem_euclid(TAU) - PI;
    let limit = max_delta.max(0.0);
    let delta = diff.clamp(-limit, limit);
    (yaw + delta + PI).rem_euclid(TAU) - PI
}

pub(super) struct MoveStep {
    pub(super) pos: Vec3,
    pub(super) yaw: f32,
    pub(super) target: Vec3,
    pub(super) speed: f32,
    pub(super) steer_sign: f32,
    pub(super) max_turn_rad: f32,
    pub(super) dt: f32,
}

/// Turns smoothly toward a clear steered direction and steps when aligned and unblocked.
/// Returns `(new_pos, new_yaw, actual_speed, moved, boxed_in)`.
pub(super) fn step_move_avoiding_blocked(
    step: MoveStep,
    ground: &dyn Fn(f32, f32) -> f32,
    blocked: &dyn Fn(f32, f32) -> bool,
) -> (Vec3, f32, f32, bool, bool) {
    let MoveStep { pos, yaw, target, speed, steer_sign, max_turn_rad, dt } = step;
    let offset = flat(target - pos);
    let dist = offset.length();
    let step_dist = (speed * dt).min(dist);
    if step_dist <= 1e-4 || dist <= 1e-4 {
        return (Vec3::new(pos.x, ground(pos.x, pos.z), pos.z), yaw, 0.0, false, false);
    }
    let base_dir = offset / dist;
    let Some(steer_dir) = pick_clear_dir(pos, base_dir, step_dist, steer_sign, blocked) else {
        return (Vec3::new(pos.x, ground(pos.x, pos.z), pos.z), yaw, 0.0, false, true);
    };

    let wanted_yaw = face_direction(steer_dir);
    let new_yaw = turn_towards(yaw, wanted_yaw, max_turn_rad);
    let move_dir = forward_from_yaw(new_yaw);
    if move_dir.dot(steer_dir) >= MIN_ALIGN_DOT && path_clear(pos, move_dir, step_dist, LOOKAHEAD_M, blocked) {
        let nx = pos.x + move_dir.x * step_dist;
        let nz = pos.z + move_dir.z * step_dist;
        let ny = ground(nx, nz);
        return (Vec3::new(nx, ny, nz), new_yaw, speed, true, false);
    }
    (Vec3::new(pos.x, ground(pos.x, pos.z), pos.z), new_yaw, 0.0, false, false)
}

fn pick_clear_dir(
    pos: Vec3,
    base_dir: Vec3,
    step_dist: f32,
    steer_sign: f32,
    blocked: &dyn Fn(f32, f32) -> bool,
) -> Option<Vec3> {
    for &deg in &STEER_DEGS {
        let signs = if deg == 0.0 { [0.0, 0.0] } else { [steer_sign, -steer_sign] };
        let count = if deg == 0.0 { 1 } else { 2 };
        for &sign in &signs[..count] {
            let dir = if deg == 0.0 {
                base_dir
            } else {
                Quat::from_rotation_y((deg * sign).to_radians()) * base_dir
            };
            if path_clear(pos, dir, step_dist, LOOKAHEAD_M, blocked) {
                return Some(dir);
            }
        }
    }
    None
}

pub(super) fn min_herd_dist_sq(horses: &[WildHorse], herd_uid: u64, player_pos: Vec3) -> Option<f32> {
    horses
        .iter()
        .filter(|h| h.herd_uid == herd_uid)
        .map(|h| flat(h.position - player_pos).length_squared())
        .min_by(f32::total_cmp)
}

pub(super) struct ThreatQuery<'a> {
    pub(super) player_pos: Vec3,
    pub(super) player_crouch: bool,
    pub(super) player_sprint: bool,
    pub(super) player_speed: f32,
    pub(super) noises: &'a [(Vec3, f32)],
}

pub(super) fn detect_herd_threat(
    horses: &[WildHorse],
    herd_uid: u64,
    q: &ThreatQuery<'_>,
    cfg: &HerdStepConfig,
) -> Option<Vec3> {
    let sprint_sq = cfg.scare_sprint_range_m * cfg.scare_sprint_range_m;
    let player_running = !q.player_crouch && q.player_sprint && q.player_speed > cfg.sprint_threshold_mps;
    if player_running
        && horses
            .iter()
            .any(|h| h.herd_uid == herd_uid && !h.is_dead() && flat(h.position - q.player_pos).length_squared() <= sprint_sq)
    {
        return Some(q.player_pos);
    }
    for &(npos, radius) in q.noises {
        if radius < cfg.loud_noise_min_radius_m {
            continue;
        }
        let r_sq = radius * radius;
        if horses
            .iter()
            .any(|h| h.herd_uid == herd_uid && !h.is_dead() && flat(h.position - npos).length_squared() <= r_sq)
        {
            return Some(npos);
        }
    }
    None
}

pub(super) fn path_clear(
    pos: Vec3,
    dir: Vec3,
    step_dist: f32,
    lookahead: f32,
    blocked: &dyn Fn(f32, f32) -> bool,
) -> bool {
    let check_dist = step_dist + lookahead;
    let steps = (check_dist / BLOCK_SUBSTEP_M).ceil().max(1.0) as usize;
    for i in 1..=steps {
        let d = (i as f32 / steps as f32) * check_dist;
        let sx = pos.x + dir.x * d;
        let sz = pos.z + dir.z * d;
        if blocked(sx, sz) {
            return false;
        }
    }
    true
}
