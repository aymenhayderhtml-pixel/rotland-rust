//! Navigation configuration and coordinate conversion between Rotland (`+X` right, `+Y` up, `-Z` forward)
//! and `landmass` (`+X` right, `+Y` forward, `+Z` up).

use std::path::Path;

use glam::Vec3;
use landmass::{CoordinateSystem, PointSampleDistance3d};
use serde::{Deserialize, Serialize};

/// Spatial grid coordinate of a single cached navmesh tile.
pub type NavTileCoord = (i32, i32);

/// Data-driven configuration loaded from `data/navigation.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NavConfig {
    /// Width/depth of one square navmesh tile in meters (`tile_size * cell_size`).
    pub tile_size_m: f32,
    /// Horizontal voxel size in meters.
    pub cell_size_m: f32,
    /// Vertical voxel step in meters.
    pub cell_height_m: f32,
    /// Agent collision radius used to erode obstacles (`0.20 m` fits `0.92 m` doorways).
    pub agent_radius_m: f32,
    /// Minimum ceiling clearance required to walk under lintels/roofs.
    pub agent_height_m: f32,
    /// Maximum step/curb height an agent can climb automatically.
    pub walkable_climb_m: f32,
    /// Maximum walkable terrain slope angle in degrees.
    pub walkable_slope_deg: f32,
    /// Minimum isolated region span radius (voxels).
    pub min_region_size: u16,
    /// Threshold region span radius below which regions merge (voxels).
    pub merge_region_size: u16,
    /// Maximum contour edge length factor (multiplied by `walkable_radius`).
    pub edge_max_len_factor: u16,
    /// Contour simplification tolerance in voxels.
    pub max_simplification_error: f32,
    /// Maximum vertices per convex polygon (`3..=6`).
    pub max_vertices_per_polygon: u16,
    /// Horizontal radius around focus point where tiles are requested/kept built.
    pub active_radius_m: f32,
    /// Horizontal radius beyond which cached tiles are evicted.
    pub keep_radius_m: f32,
    /// Maximum synchronous tile builds allowed in a single frame.
    pub max_sync_tile_builds_per_frame: usize,
    /// Soft frame-time budget in milliseconds for synchronous tile builds.
    pub max_tile_build_time_ms: f32,
    /// Soft frame-time budget in milliseconds for gathering tile inputs on the main thread
    /// before the background worker (at most one gather may overshoot it).
    pub max_gather_time_ms: f32,
    /// Fixed lower Y bound for tile heightfields (quantized multiple of `cell_height_m`).
    pub min_height_m: f32,
    /// Fixed upper Y bound for tile heightfields.
    pub max_height_m: f32,
    /// Horizontal search tolerance when snapping endpoints onto navmesh.
    pub sample_horiz_m: f32,
    /// Vertical upward tolerance when snapping endpoints onto navmesh.
    pub sample_above_m: f32,
    /// Vertical downward tolerance when snapping endpoints onto navmesh.
    pub sample_below_m: f32,
    /// Distance at which an agent advances to the next waypoint.
    pub waypoint_reach_m: f32,
    /// Minimum interval between routine navmesh path recomputations.
    pub repath_interval_s: f32,
    /// Target drift threshold that triggers an immediate repath.
    pub target_move_repath_m: f32,
    /// Interval between stuck-progress checks.
    pub stuck_check_interval_s: f32,
    /// Minimum XZ displacement over `stuck_check_interval_s` before triggering stuck recovery.
    pub stuck_min_move_m: f32,
    /// Duration of temporary stuck fallback steering before retrying a fresh navmesh path.
    pub fallback_timeout_s: f32,
    /// Direct clear-line distance below which companions/dog keep direct steering.
    pub direct_distance_m: f32,
    /// Reach within which dog/companions/survivors push open a closed unboarded door.
    pub door_open_reach_m: f32,
}

impl Default for NavConfig {
    fn default() -> Self {
        Self {
            // data: navigation.json
            tile_size_m: 24.0,
            // data: navigation.json
            cell_size_m: 0.15,
            // data: navigation.json
            cell_height_m: 0.10,
            // data: navigation.json
            agent_radius_m: 0.15,
            // data: navigation.json
            agent_height_m: 1.60,
            // data: navigation.json
            walkable_climb_m: 0.40,
            // data: navigation.json
            walkable_slope_deg: 45.0,
            // data: navigation.json
            min_region_size: 4,
            // data: navigation.json
            merge_region_size: 12,
            // data: navigation.json
            edge_max_len_factor: 12,
            // data: navigation.json
            max_simplification_error: 1.3,
            // data: navigation.json
            max_vertices_per_polygon: 6,
            // data: navigation.json
            active_radius_m: 72.0,
            // data: navigation.json
            keep_radius_m: 96.0,
            // data: navigation.json
            max_sync_tile_builds_per_frame: 1,
            // data: navigation.json
            max_tile_build_time_ms: 3.0,
            // data: navigation.json maxGatherTimeMs
            max_gather_time_ms: 1.5,
            // data: navigation.json
            min_height_m: -32.0,
            // data: navigation.json
            max_height_m: 128.0,
            // data: navigation.json
            sample_horiz_m: 2.5,
            // data: navigation.json
            sample_above_m: 2.0,
            // data: navigation.json
            sample_below_m: 3.0,
            // data: navigation.json
            waypoint_reach_m: 0.65,
            // data: navigation.json
            repath_interval_s: 0.45,
            // data: navigation.json
            target_move_repath_m: 1.0,
            // data: navigation.json
            stuck_check_interval_s: 0.60,
            // data: navigation.json
            stuck_min_move_m: 0.22,
            // data: navigation.json
            fallback_timeout_s: 2.0,
            // data: navigation.json
            direct_distance_m: 3.5,
            // data: navigation.json
            door_open_reach_m: 2.2,
        }
    }
}

impl NavConfig {
    /// Loads `data/navigation.json`, falling back to compiled defaults if absent.
    pub fn from_repo() -> Self {
        Self::load(&paths::repo_path("data/navigation.json")).unwrap_or_default()
    }

    /// Loads config from a specific JSON path.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Returns landmass point-sampling tolerances derived from this config.
    pub fn point_sample_distance(&self) -> PointSampleDistance3d {
        PointSampleDistance3d {
            horizontal_distance: self.sample_horiz_m,
            distance_above: self.sample_above_m,
            distance_below: self.sample_below_m,
            // new: DECISIONS 2026-12-06 (prefer ground directly below query over horizontal offset)
            vertical_preference_ratio: 2.0,
            animation_link_max_vertical_distance: self.walkable_climb_m,
        }
    }

    /// Returns the tile voxel count per axis (`tile_size_m / cell_size_m`).
    pub fn tile_voxels(&self) -> u16 {
        ((self.tile_size_m / self.cell_size_m).round() as u16).max(4)
    }

    /// Returns border padding width in meters added around each tile for voxel erosion & stitching.
    pub fn border_margin_m(&self) -> f32 {
        let walkable_radius = (self.agent_radius_m / self.cell_size_m).ceil();
        // new: DECISIONS 2026-12-06 (matches rerecast border_size = walkable_radius + 3)
        (walkable_radius + 3.0) * self.cell_size_m
    }
}

/// Converts a world-space position to its enclosing tile coordinate.
pub fn world_to_tile(pos: Vec3, cfg: &NavConfig) -> NavTileCoord {
    (
        (pos.x / cfg.tile_size_m).floor() as i32,
        (pos.z / cfg.tile_size_m).floor() as i32,
    )
}

/// Returns the XZ `(min, max)` bounds in meters for `coord`.
pub fn tile_bounds(coord: NavTileCoord, cfg: &NavConfig) -> ([f32; 2], [f32; 2]) {
    let min_x = coord.0 as f32 * cfg.tile_size_m;
    let min_z = coord.1 as f32 * cfg.tile_size_m;
    (
        [min_x, min_z],
        [min_x + cfg.tile_size_m, min_z + cfg.tile_size_m],
    )
}

/// Returns the horizontal center of tile `coord`.
pub fn tile_center(coord: NavTileCoord, cfg: &NavConfig) -> [f32; 2] {
    let ([min_x, min_z], [max_x, max_z]) = tile_bounds(coord, cfg);
    [(min_x + max_x) * 0.5, (min_z + max_z) * 0.5]
}

/// Coordinate bridge mapping Rotland world space (`+X` right, `+Y` up, `-Z` forward)
/// into `landmass` standard space (`+X` right, `+Y` forward, `+Z` up) via a proper rotation.
pub struct RotlandCoords;

impl CoordinateSystem for RotlandCoords {
    type Coordinate = [f32; 3];
    type SampleDistance = PointSampleDistance3d;

    // Rotation `(x, y, z) -> (x, -z, y)` has determinant +1, preserving CCW winding.
    const FLIP_POLYGONS: bool = false;

    fn to_landmass(v: &Self::Coordinate) -> landmass::Vec3 {
        landmass::Vec3::new(v[0], -v[2], v[1])
    }

    fn from_landmass(v: &landmass::Vec3) -> Self::Coordinate {
        [v.x, v.z, -v.y]
    }
}
