//! Getting on a motorbike (V1 mount): the timer and the path from the player's spot to the seat.
//!
//! Plain numbers only, so it can be tested without a world or a renderer.

use std::f32::consts::{PI, TAU};

use glam::{Mat4, Vec3};

/// The seat sits this much above the bike's root (the player's feet).
pub const SEAT_LIFT_M: f32 = 0.3;

/// One getting-on in progress: where the rider started and how long it takes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BikeMount {
    pub elapsed: f32,
    pub total: f32,
    pub from: Vec3,
    pub from_yaw: f32,
}

impl BikeMount {
    pub fn new(from: Vec3, from_yaw: f32, total: f32) -> Self {
        Self { elapsed: 0.0, total, from, from_yaw }
    }

    /// Moves the timer on by `dt`. Returns true once the mount is finished.
    pub fn tick(&mut self, dt: f32) -> bool {
        self.elapsed += dt.max(0.0);
        self.elapsed >= self.total
    }

    /// 0 at the start, 1 when the rider is on the seat.
    pub fn progress(&self) -> f32 {
        mount_progress(self.elapsed, self.total)
    }
}

/// Share of a mount done, clamped to 0..1. A zero-length mount is already done.
pub fn mount_progress(elapsed: f32, total: f32) -> f32 {
    if total <= 0.0 {
        return 1.0;
    }
    (elapsed / total).clamp(0.0, 1.0)
}

/// The rider's foot position on the way up: eased from `from` to `to`, with an arc of `arc_m`.
pub fn mount_position(from: Vec3, to: Vec3, s: f32, arc_m: f32) -> Vec3 {
    let e = s * s * (3.0 - 2.0 * s);
    from.lerp(to, e) + Vec3::Y * (arc_m * (PI * s).sin())
}

/// Turns from `from` to `to` by the short way round (radians).
pub fn mount_yaw(from: f32, to: f32, s: f32) -> f32 {
    let diff = (to - from + PI).rem_euclid(TAU) - PI;
    from + diff * s
}

/// The rider's root matrix during the mount, same layout as the seated `rider_world`.
pub fn mount_rider_world(m: &BikeMount, bike_pos: Vec3, bike_yaw: f32, arc_m: f32) -> Mat4 {
    let s = m.progress();
    let seat = bike_pos + Vec3::Y * SEAT_LIFT_M;
    let root = mount_position(m.from, seat, s, arc_m) - Vec3::Y * SEAT_LIFT_M;
    Mat4::from_translation(root)
        * Mat4::from_rotation_y(mount_yaw(m.from_yaw, bike_yaw, s))
        * Mat4::from_translation(Vec3::new(0.0, 0.36, 0.16))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mount_timer_runs_to_the_end_and_clamps() {
        let mut m = BikeMount::new(Vec3::ZERO, 0.0, 0.8);
        assert!(!m.tick(0.5));
        assert!((m.progress() - 0.625).abs() < 1e-5);
        assert!(m.tick(0.5));
        assert_eq!(m.progress(), 1.0);
        assert_eq!(mount_progress(1.0, 0.0), 1.0);
        assert_eq!(mount_progress(-1.0, 0.8), 0.0);
    }

    #[test]
    fn mount_path_starts_at_the_ground_and_arcs_up_to_the_seat() {
        let from = Vec3::new(0.0, 0.0, 0.0);
        let to = Vec3::new(2.0, 0.3, 0.0);
        assert!(mount_position(from, to, 0.0, 0.5).distance(from) < 1e-5);
        assert!(mount_position(from, to, 1.0, 0.5).distance(to) < 1e-5);
        // Half way the rider is above the straight line between the two spots
        let mid = mount_position(from, to, 0.5, 0.5);
        assert!(mid.y > 0.3 * 0.5 + 0.4);
    }

    #[test]
    fn mount_yaw_takes_the_short_way_round() {
        let turned = mount_yaw(PI * 0.9, -PI * 0.9, 0.5);
        // From 162 degrees to -162 degrees is a short 36 degree turn through 180, not 324 back
        assert!((turned.abs() - PI).abs() < 1e-4);
    }
}
