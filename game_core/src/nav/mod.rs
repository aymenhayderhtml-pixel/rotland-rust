//! Pure-logic navmesh module built on `rerecast` + `landmass` for dogs, squad companions,
//! and camp survivors. Zombie hordes continue using flow fields.

pub mod build;
pub mod config;
pub mod follower;
pub mod geometry;
pub mod system;

#[cfg(test)]
mod tests;

pub use build::{build_tile_navmesh, BuiltNavTile};
pub use config::{tile_bounds, tile_center, world_to_tile, NavConfig, NavTileCoord, RotlandCoords};
pub use follower::{
    ray_blocked_wide_xz, ray_blocked_xz, smooth_collinear_waypoints, NavAgentOutput, NavPathFollower,
};
pub use geometry::NavInputMesh;
pub use system::{NavDebugSnapshot, NavQuery, NavSystem};
