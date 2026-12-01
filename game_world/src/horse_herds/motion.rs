//! Horizontal movement and blocked-cell steering for wild herd horses.

use glam::{Quat, Vec3};

// new: DECISIONS 2026-12-01 (sub-step resolution when checking blocked cells)
const BLOCK_SUBSTEP_M: f32 = 0.4;
// new: DECISIONS 2026-12-01 (forward lookahead clearance beyond step endpoint)
const LOOKAHEAD_M: f32 = 0.5;
// new: DECISIONS 2026-12-01 (steering sweep angles in degrees to route around blocked spots)
const STEER_DEGS: [f32; 8] = [0.0, 25.0, 50.0, 75.0, 90.0, 115.0, 145.0, 175.0];

#[inline]
pub(super) fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

/// Godot yaw convention: forward = (-sin yaw, 0, -cos yaw).
#[inline]
pub(super) fn face_direction(dir: Vec3) -> f32 {
    (-dir.x).atan2(-dir.z)
}

pub(super) struct MoveStep {
    pub(super) pos: Vec3,
    pub(super) yaw: f32,
    pub(super) target: Vec3,
    pub(super) speed: f32,
    pub(super) steer_sign: f32,
    pub(super) dt: f32,
}

/// Steps `step.pos` toward `step.target` at `step.speed`, steering around `blocked` and grounding with `ground`.
/// Returns `(new_pos, new_yaw, actual_speed, moved)`.
pub(super) fn step_move_avoiding_blocked(
    step: MoveStep,
    ground: &dyn Fn(f32, f32) -> f32,
    blocked: &dyn Fn(f32, f32) -> bool,
) -> (Vec3, f32, f32, bool) {
    let MoveStep { pos, yaw, target, speed, steer_sign, dt } = step;
    let offset = flat(target - pos);
    let dist = offset.length();
    let step_dist = (speed * dt).min(dist);
    if step_dist <= 1e-4 || dist <= 1e-4 {
        return (Vec3::new(pos.x, ground(pos.x, pos.z), pos.z), yaw, 0.0, false);
    }
    let base_dir = offset / dist;

    for &deg in &STEER_DEGS {
        let signs = if deg == 0.0 {
            [0.0, 0.0]
        } else {
            [steer_sign, -steer_sign]
        };
        let count = if deg == 0.0 { 1 } else { 2 };
        for &sign in &signs[..count] {
            let dir = if deg == 0.0 {
                base_dir
            } else {
                Quat::from_rotation_y((deg * sign).to_radians()) * base_dir
            };
            if path_clear(pos, dir, step_dist, blocked) {
                let nx = pos.x + dir.x * step_dist;
                let nz = pos.z + dir.z * step_dist;
                let ny = ground(nx, nz);
                return (Vec3::new(nx, ny, nz), face_direction(dir), speed, true);
            }
        }
    }

    (Vec3::new(pos.x, ground(pos.x, pos.z), pos.z), yaw, 0.0, false)
}

fn path_clear(pos: Vec3, dir: Vec3, step_dist: f32, blocked: &dyn Fn(f32, f32) -> bool) -> bool {
    let check_dist = step_dist + LOOKAHEAD_M;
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
