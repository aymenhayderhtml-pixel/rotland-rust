//! Follow/stay locomotion, gait hysteresis, and out-of-view catch-up teleport for tamed horses.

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

fn is_in_view(point: Vec3, player_pos: Vec3, flat_fwd: Vec3) -> bool {
    let offset = flat(point - player_pos);
    let len_sq = offset.length_squared();
    if len_sq < 1e-6 {
        return false;
    }
    // new: DECISIONS 2026-12-01 (view-cone dot threshold: never teleport in front of view)
    (offset / len_sq.sqrt()).dot(flat_fwd) >= 0.35
}

fn choose_gait(current_clip: &str, dist_to_target: f32, cfg: &HorseConfig) -> &'static str {
    match current_clip {
        "walk" => {
            if dist_to_target <= cfg.stop_distance_m {
                "idle"
            } else if dist_to_target > cfg.gallop_up_distance_m {
                "gallop"
            } else if dist_to_target > cfg.trot_up_distance_m {
                "trot"
            } else {
                "walk"
            }
        }
        "trot" => {
            if dist_to_target <= cfg.stop_distance_m {
                "idle"
            } else if dist_to_target <= cfg.trot_down_distance_m {
                "walk"
            } else if dist_to_target > cfg.gallop_up_distance_m {
                "gallop"
            } else {
                "trot"
            }
        }
        "gallop" => {
            if dist_to_target <= cfg.stop_distance_m {
                "idle"
            } else if dist_to_target <= cfg.trot_down_distance_m {
                "walk"
            } else if dist_to_target <= cfg.gallop_down_distance_m {
                "trot"
            } else {
                "gallop"
            }
        }
        _ => {
            if dist_to_target > cfg.gallop_up_distance_m {
                "gallop"
            } else if dist_to_target > cfg.trot_up_distance_m {
                "trot"
            } else if dist_to_target > cfg.walk_start_distance_m {
                "walk"
            } else {
                "idle"
            }
        }
    }
}

/// Steps companion follow/stay behavior for a tamed horse, returning desired horizontal velocity (m/s).
///
/// The follow target lies `follow_distance_m` from `player_pos` along the player-to-horse line
/// (falling back behind `camera_forward` when standing directly on `player_pos`).
/// `camera_forward` is used only for the in-view teleport check and to pick the behind-view
/// teleport candidate passed to `free_spot`; `free_spot` must return a valid ground/clear point
/// (never in view), otherwise the horse does not move.
pub fn follow_step(
    horse: &mut TamedHorse,
    player_pos: Vec3,
    camera_forward: Vec3,
    free_spot: &dyn Fn(Vec3) -> Option<Vec3>,
    cfg: &HorseConfig,
) -> Vec3 {
    if horse.mode == HorseMode::Stay {
        horse.speed = 0.0;
        horse.clip = "idle".to_string();
        return Vec3::ZERO;
    }

    let flat_fwd = flat_forward(camera_forward);
    let from_player = flat(horse.position - player_pos);
    let dist_to_player = from_player.length();

    if dist_to_player > cfg.teleport_distance_m && !is_in_view(horse.position, player_pos, flat_fwd)
    {
        let candidate = player_pos - flat_fwd * cfg.teleport_behind_m;
        if let Some(spot) = free_spot(candidate)
            && !is_in_view(spot, player_pos, flat_fwd)
        {
            horse.position = spot;
            horse.yaw = face_direction(flat_fwd);
        }
        horse.speed = 0.0;
        horse.clip = "idle".to_string();
        return Vec3::ZERO;
    }

    let away_dir = if dist_to_player > 1e-4 {
        from_player / dist_to_player
    } else {
        -flat_fwd
    };
    let target = player_pos + away_dir * cfg.follow_distance_m;
    let offset = flat(target - horse.position);
    let dist_to_target = offset.length();

    let next_clip = choose_gait(horse.clip.as_str(), dist_to_target, cfg);
    if next_clip == "idle" || dist_to_target <= 1e-4 {
        horse.speed = 0.0;
        horse.clip = "idle".to_string();
        return Vec3::ZERO;
    }

    let speed = match next_clip {
        "gallop" => cfg.gallop_speed_mps,
        "trot" => cfg.trot_speed_mps,
        _ => cfg.walk_speed_mps,
    };
    let dir = offset / dist_to_target;
    horse.yaw = face_direction(dir);
    horse.speed = speed;
    horse.clip = next_clip.to_string();
    dir * speed
}
