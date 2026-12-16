//! The follow math of the carts: the hand cart trails the player, the trailer trails a car.
//! Pure functions on the ground plane (x, z), easy to test without a world.

use glam::{Vec2, Vec3};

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

/// One frame of the hand cart, pulled like a tow bar (Issue 014): the middle of the two grips is
/// held `handPullDistanceM - handGripForwardM` behind the player, and the cart swings behind that
/// point. It never jumps: one frame moves it at most `handMaxSpeedMps * dt`.
pub fn pull_pose(
    prev: Vec2,
    prev_yaw: f32,
    player: Vec2,
    player_yaw: f32,
    cfg: &CartConfig,
    dt: f32,
) -> FollowPose {
    let anchor = player - yaw_forward(player_yaw) * (cfg.hand_pull_distance_m - cfg.hand_grip_forward_m);
    let dir = (anchor - prev).try_normalize().unwrap_or_else(|| yaw_forward(prev_yaw));
    let target = anchor - dir * cfg.hand_grip_forward_m;
    let step = (target - prev).clamp_length_max(cfg.hand_max_speed_mps * dt.max(0.0));
    let pos = prev + step;
    let yaw = (anchor - pos).try_normalize().map_or(prev_yaw, yaw_of);
    FollowPose { pos, yaw }
}

/// World positions `[left, right]` of the hand cart's two grips (left/right as seen from behind
/// the cart, the same as the puller's hands). `ground_y` is the ground under the cart.
pub fn hand_grip_points(pos: Vec2, ground_y: f32, yaw: f32, cfg: &CartConfig) -> [Vec3; 2] {
    let fwd = yaw_forward(yaw);
    let right = Vec2::new(yaw.cos(), -yaw.sin());
    let mid = pos + fwd * cfg.hand_grip_forward_m;
    let y = ground_y + cfg.hand_grip_height_m;
    [-1.0, 1.0].map(|side| {
        let p = mid + right * (side * cfg.hand_grip_half_width_m);
        Vec3::new(p.x, y, p.y)
    })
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
