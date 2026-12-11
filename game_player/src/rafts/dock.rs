//! The dock: a build piece on a shore where rafts park. A raft counts as parked when it is close
//! to the dock in the dock's own frame.

use glam::Vec2;

use super::config::DockTuning;

/// One placed dock. `pos` is the centre on XZ; `yaw` turns it the same way as a raft.
#[derive(Clone, Debug, PartialEq)]
pub struct Dock {
    pub id: String,
    pub pos: Vec2,
    pub yaw: f32,
}

/// True when a point is within `park_reach_m` of the dock's deck, measured in the dock's frame.
pub fn is_parked(point: Vec2, dock: &Dock, cfg: &DockTuning) -> bool {
    let offset = point - dock.pos;
    let forward = Vec2::new(-dock.yaw.sin(), -dock.yaw.cos());
    let right = Vec2::new(dock.yaw.cos(), -dock.yaw.sin());
    let along = offset.dot(forward).abs();
    let across = offset.dot(right).abs();
    along <= cfg.half_length_m + cfg.park_reach_m && across <= cfg.half_width_m + cfg.park_reach_m
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dock() -> Dock {
        Dock { id: "d".into(), pos: Vec2::new(10.0, 10.0), yaw: 0.0 }
    }

    #[test]
    fn close_point_is_parked_and_far_point_is_not() {
        let cfg = DockTuning::default();
        assert!(is_parked(Vec2::new(10.0, 10.0 - 4.0), &dock(), &cfg));
        assert!(!is_parked(Vec2::new(10.0, 10.0 - 30.0), &dock(), &cfg));
        assert!(!is_parked(Vec2::new(10.0 + 9.0, 10.0), &dock(), &cfg));
    }
}
