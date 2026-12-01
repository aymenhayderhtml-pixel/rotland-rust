//! Follow/stay locomotion and out-of-view catch-up teleport rules for tamed horses.

use glam::Vec3;

use super::config::HorseConfig;
use super::state::{HorseMode, TamedHorse};

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

fn flat_forward(forward: Vec3) -> Vec3 {
    let f = flat(forward);
    if f.length_squared() < 1e-4 {
        Vec3::NEG_Z
    } else {
        f.normalize()
    }
}

/// Godot convention yaw (`forward = (-sin yaw, 0, -cos yaw)`).
fn face_direction(dir: Vec3) -> f32 {
    (-dir.x).atan2(-dir.z)
}

/// Computes the follow target point `follow_distance_m` behind `player_pos`.
pub fn behind_player(player_pos: Vec3, player_forward: Vec3, follow_distance_m: f32) -> Vec3 {
    let flat_fwd = flat_forward(player_forward);
    player_pos - flat_fwd * follow_distance_m
}

/// Steps companion follow/stay behavior for a tamed horse, returning desired horizontal velocity (m/s).
///
/// `player_forward` is used both to pick the follow target behind the player and for the
/// "in view" teleport guard. Callers such as `R51-06b` pass the **camera's** forward vector
/// so a distant horse never teleports while visible in front of the player.
pub fn follow_step(
    horse: &mut TamedHorse,
    player_pos: Vec3,
    player_forward: Vec3,
    _dt: f32,
    cfg: &HorseConfig,
) -> Vec3 {
    if horse.mode == HorseMode::Stay {
        horse.speed = 0.0;
        horse.clip = "idle".to_string();
        return Vec3::ZERO;
    }

    let flat_fwd = flat_forward(player_forward);
    let from_player = flat(horse.position - player_pos);
    let dist_to_player = from_player.length();

    if dist_to_player > cfg.teleport_distance_m {
        // new: DECISIONS 2026-12-01 (view-cone dot threshold: never teleport in front of view)
        let in_view_dot = from_player.normalize_or_zero().dot(flat_fwd);
        if in_view_dot < 0.35 {
            horse.position = player_pos - flat_fwd * cfg.teleport_behind_m;
            horse.yaw = face_direction(flat_fwd);
            horse.speed = 0.0;
            horse.clip = "idle".to_string();
            return Vec3::ZERO;
        }
    }

    let target = behind_player(player_pos, flat_fwd, cfg.follow_distance_m);
    let offset = flat(target - horse.position);
    let dist_to_target = offset.length();

    if dist_to_target <= cfg.stop_distance_m {
        horse.speed = 0.0;
        horse.clip = "idle".to_string();
        return Vec3::ZERO;
    }

    let dir = offset / dist_to_target;
    let (clip, speed) = if dist_to_player > cfg.catch_up_distance_m {
        ("gallop", cfg.gallop_speed_mps)
    } else if dist_to_target > cfg.follow_distance_m {
        ("trot", cfg.trot_speed_mps)
    } else {
        ("walk", cfg.walk_speed_mps)
    };

    horse.yaw = face_direction(dir);
    horse.speed = speed;
    horse.clip = clip.to_string();
    dir * speed
}
