//! Zombie wading rule (pure, no GPU): zombies wade only knee-deep water.
//!
//! Numbers come from `data/boats.json` `zombieWade` (R49-04). The Rust defaults below
//! carry the same values and must match that file.

/// How far zombies may wade into the lake, and how far they reach to hit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZombieWade {
    /// data: boats.json zombieWade.maxDepthM (equals KNEE_HEIGHT in steering.rs)
    pub max_depth_m: f32,
    /// data: boats.json zombieWade.grabReachM
    pub grab_reach_m: f32,
}

impl Default for ZombieWade {
    fn default() -> Self {
        Self {
            max_depth_m: 0.5,
            grab_reach_m: 1.5,
        }
    }
}

/// True when a zombie may step onto a cell with this water depth (land is depth 0).
pub fn water_step_allowed(depth_at_target_m: f32, wade: &ZombieWade) -> bool {
    depth_at_target_m <= wade.max_depth_m
}

/// True when a zombie standing at `zombie_depth_m` may hit a player `player_dist_m` away.
/// A zombie in deep water cannot strike.
pub fn can_strike_from_water(zombie_depth_m: f32, player_dist_m: f32, wade: &ZombieWade) -> bool {
    water_step_allowed(zombie_depth_m, wade) && player_dist_m <= wade.grab_reach_m
}
