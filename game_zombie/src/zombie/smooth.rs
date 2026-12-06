//! Smooth steering limits (R78 S5): a zombie can only change its speed by `max_accel` m/s per second and
//! turn by `max_turn` rad/s. Stops feeler jitter from snapping the body. Pure maths, no world access.

use std::f32::consts::{PI, TAU};

use glam::Vec3;

/// Steers the flat velocity `current` toward `wish` (R78 S5). The speed ramps by at most `accel` (speeding
/// up) or `brake` (slowing down) m/s per second. The direction turns by at most `max_turn` rad/s, so a
/// sharp detour (feelers around a wall) starts at once and is never carried sideways into the wall.
pub fn steer_velocity(current: Vec3, wish: Vec3, accel: f32, brake: f32, max_turn: f32, dt: f32) -> Vec3 {
    let dt = dt.max(0.0);
    let cur = Vec3::new(current.x, 0.0, current.z);
    let want = Vec3::new(wish.x, 0.0, wish.z);
    let cur_speed = cur.length();
    let wish_speed = want.length();
    let rate = if wish_speed < cur_speed { brake } else { accel };
    let speed = move_toward(cur_speed, wish_speed, rate * dt);
    let dir = if wish_speed < 1e-4 {
        if cur_speed > 1e-4 { cur / cur_speed } else { Vec3::ZERO }
    } else if cur_speed < 1e-4 {
        want / wish_speed
    } else {
        turn_dir(cur / cur_speed, want / wish_speed, max_turn * dt)
    };
    dir * speed
}

fn move_toward(value: f32, target: f32, step: f32) -> f32 {
    if (target - value).abs() <= step {
        target
    } else {
        value + step * (target - value).signum()
    }
}

/// Turns the unit flat direction `from` toward `to` by at most `max_angle` radians.
fn turn_dir(from: Vec3, to: Vec3, max_angle: f32) -> Vec3 {
    let a0 = from.x.atan2(from.z);
    let a1 = to.x.atan2(to.z);
    let yaw = turn_toward(a0, a1, max_angle, 1.0);
    Vec3::new(yaw.sin(), 0.0, yaw.cos())
}

/// Turns `yaw` toward `target` by at most `max_turn * dt` radians (shortest way round).
pub fn turn_toward(yaw: f32, target: f32, max_turn: f32, dt: f32) -> f32 {
    let diff = wrap_angle(target - yaw);
    let step = max_turn * dt.max(0.0);
    yaw + diff.clamp(-step, step)
}

fn wrap_angle(a: f32) -> f32 {
    (a + PI).rem_euclid(TAU) - PI
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accel_limit_caps_the_speed_change() {
        let v = steer_velocity(Vec3::ZERO, Vec3::new(3.0, 0.0, 0.0), 2.0, 24.0, 10.0, 0.1);
        assert!((v.x - 0.2).abs() < 1e-5, "{v:?}");
        let mut cur = Vec3::ZERO;
        for _ in 0..100 {
            cur = steer_velocity(cur, Vec3::new(3.0, 0.0, 0.0), 2.0, 24.0, 10.0, 0.1);
            assert!(cur.x <= 3.0 + 1e-5);
        }
        assert!((cur.x - 3.0).abs() < 1e-5);
    }

    #[test]
    fn brake_is_quicker_than_accel() {
        let fast = Vec3::new(3.0, 0.0, 0.0);
        let stop = steer_velocity(fast, Vec3::ZERO, 2.0, 24.0, 10.0, 0.1);
        assert!((stop.x - 0.6).abs() < 1e-5, "{stop:?}");
    }

    #[test]
    fn steady_wish_is_reached_unchanged() {
        let wish = Vec3::new(1.0, 0.0, 1.0);
        let v = steer_velocity(wish, wish, 2.0, 24.0, 6.0, 0.05);
        assert!((v - wish).length() < 1e-5, "{v:?}");
    }

    #[test]
    fn direction_turns_at_the_limit_not_at_once() {
        // a 180 degree detour at 6 rad/s takes about 0.52 s: the first frame still points forward
        let cur = Vec3::new(2.0, 0.0, 0.0);
        let wish = Vec3::new(-2.0, 0.0, 0.0);
        let v = steer_velocity(cur, wish, 4.0, 24.0, 6.0, 0.05);
        assert!(v.x > 0.0, "turned at once: {v:?}");
        let mut turned = v;
        for _ in 0..20 {
            turned = steer_velocity(turned, wish, 4.0, 24.0, 6.0, 0.05);
        }
        assert!(turned.x < 0.0, "never turned: {turned:?}");
    }

    #[test]
    fn turn_limit_caps_the_yaw_change_each_step() {
        let yaw = turn_toward(0.0, PI / 2.0, 2.0, 0.1);
        assert!((yaw - 0.2).abs() < 1e-5);
    }

    #[test]
    fn turn_takes_the_short_way_round() {
        // from +170 deg to -170 deg is a 20 deg turn, not 340 deg
        let start = 170f32.to_radians();
        let target = (-170f32).to_radians();
        let yaw = turn_toward(start, target, 10.0, 0.1);
        let moved = wrap_angle(yaw - start);
        assert!(moved > 0.0 && moved <= 1.0 + 1e-5, "moved {moved}");
    }

    #[test]
    fn jitter_is_damped() {
        // wish flips sign every frame: the speed barely moves
        let mut cur = Vec3::new(1.0, 0.0, 0.0);
        let mut max_step = 0.0f32;
        for i in 0..60 {
            let wish = if i % 2 == 0 { Vec3::new(-1.0, 0.0, 0.0) } else { Vec3::new(1.0, 0.0, 0.0) };
            let next = steer_velocity(cur, wish, 2.0, 24.0, 6.0, 0.05);
            max_step = max_step.max((next - cur).length());
            cur = next;
        }
        assert!(max_step <= 24.0 * 0.05 + 1e-5);
    }
}
