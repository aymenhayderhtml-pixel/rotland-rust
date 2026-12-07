//! Data types exchanged with the wall pile-up tracker.

use std::collections::HashMap;

use glam::Vec3;

/// Snapshot of one zombie passed into [`PileTracker::step`](super::PileTracker::step).
#[derive(Clone, Debug)]
pub struct PileMember {
    pub id: u64,
    pub kind: String,
    pub position: Vec3,
    pub ground_y: f32,
    pub banging: bool,
    pub staggered: bool,
    pub dead: bool,
}

/// Active climbing role for one zombie.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PileRole {
    /// Climbing up the outside of the wall on a pile of zombies.
    Rising {
        wall_spot: Vec3,
        inside_spot: Vec3,
        climb_y: f32,
        target_height: f32,
        falling: bool,
    },
    /// Moving horizontally across the top of the wall into camp.
    Crossing {
        inside_spot: Vec3,
        climb_y: f32,
    },
    /// Dropping to ground height inside the camp after crossing the wall.
    Descending {
        climb_y: f32,
    },
    /// Has climbed over the wall this siege; now hunts inside camp.
    ClimbedOver,
}

/// Per-frame position and animation override for a zombie actively climbing or descending.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PilePoseOverride {
    pub position: Vec3,
    pub yaw: f32,
    pub crossing: bool,
}

/// Visual pile cluster marker for the F1 debug view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PileSpotInfo {
    pub pos: Vec3,
    pub base_count: usize,
    pub climber_count: usize,
}

/// Output of one [`PileTracker::step`](super::PileTracker::step) call.
#[derive(Clone, Debug, Default)]
pub struct PileStepOut {
    pub overrides: HashMap<u64, PilePoseOverride>,
    pub newly_climbed_over: Vec<u64>,
    pub spots: Vec<PileSpotInfo>,
}
