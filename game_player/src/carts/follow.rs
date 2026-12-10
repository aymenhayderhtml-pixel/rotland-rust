//! The follow math of the carts: the hand cart trails the player, the trailer trails a car.
//! Pure functions on the ground plane (x, z), easy to test without a world.

use glam::Vec2;

use super::config::CartConfig;

/// Where a cart is and which way it faces after one frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FollowPose {
    pub pos: Vec2,
    pub yaw: f32,
}

/// Forward direction of a yaw on the ground plane (AGENTS rule 5: `(-sin, -cos)`).
pub fn yaw_forward(yaw: f32) -> Vec2 {
    Vec2::new(-yaw.sin(), -yaw.cos())
}

/// The yaw that faces `dir` (the inverse of [`yaw_forward`]).
pub fn yaw_of(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

/// Wraps an angle into `(-PI, PI]`, so a turn takes the short way around.
pub fn wrap_pi(a: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let mut w = (a + PI).rem_euclid(TAU) - PI;
    if w <= -PI {
        w += TAU;
    }
    w
}

/// Eases `from` toward `to` along the shortest arc, `rate` per second.
pub fn lerp_angle(from: f32, to: f32, rate: f32, dt: f32) -> f32 {
    let weight = 1.0 - (-rate.max(0.0) * dt.max(0.0)).exp();
    wrap_pi(from + wrap_pi(to - from) * weight)
}

/// One frame of the hand cart: it trails `handPullDistanceM` behind the player and turns toward
/// the way it is being pulled. It never jumps: one frame moves it at most `handMaxSpeedMps * dt`.
pub fn pull_pose(
    prev: Vec2,
    prev_yaw: f32,
    player: Vec2,
    player_yaw: f32,
    cfg: &CartConfig,
    dt: f32,
) -> FollowPose {
    let target = player - yaw_forward(player_yaw) * cfg.hand_pull_distance_m;
    let step = (target - prev).clamp_length_max(cfg.hand_max_speed_mps * dt.max(0.0));
    let pos = prev + step;
    let yaw = if step.length_squared() > 1.0e-6 {
        lerp_angle(prev_yaw, yaw_of(step), cfg.hand_yaw_lerp, dt)
    } else {
        lerp_angle(prev_yaw, player_yaw, cfg.hand_yaw_lerp, dt)
    };
    FollowPose { pos, yaw }
}

/// One frame of the trailer: it sits `trailerHitchGapM` behind the car's rear point and its yaw
/// eases toward the car's yaw (a simple hitch, no physics).
pub fn hitch_pose(
    prev: Vec2,
    prev_yaw: f32,
    car_rear: Vec2,
    car_yaw: f32,
    cfg: &CartConfig,
    dt: f32,
) -> FollowPose {
    let target = car_rear - yaw_forward(car_yaw) * cfg.trailer_hitch_gap_m;
    let step = (target - prev).clamp_length_max(cfg.trailer_max_speed_mps * dt.max(0.0));
    FollowPose {
        pos: prev + step,
        yaw: lerp_angle(prev_yaw, car_yaw, cfg.trailer_yaw_lerp, dt),
    }
}
