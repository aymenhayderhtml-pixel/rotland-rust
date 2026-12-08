//! Navmesh tile cache, `landmass` `Archipelago`, path queries, and F1 debug snapshot extraction.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;
use std::time::Instant;

use glam::Vec3;
use landmass::debug::{draw_archipelago_debug, DebugDrawer, LineType, PointType, TriangleType};
use landmass::{
    Archipelago, ArchipelagoOptions, FromAgentRadius, Island, IslandId, PathStep,
    PermittedAnimationLinks, Transform,
};

use super::build::{build_tile_navmesh, BuiltNavTile};
use super::config::{tile_center, world_to_tile, NavConfig, NavTileCoord, RotlandCoords};
use super::geometry::NavInputMesh;

/// Snapshot of F1 navigation debug geometry: navmesh boundary/connectivity edges and active agent paths.
#[derive(Clone, Debug, Default)]
pub struct NavDebugSnapshot {
    /// Outer impassable boundary edges (`(a, b)` world positions).
    pub boundary_edges: Vec<[Vec3; 2]>,
    /// Internal nav polygon connectivity edges (`(a, b)` world positions).
    pub interior_edges: Vec<[Vec3; 2]>,
    /// Seam links connecting adjacent cached tiles (`(a, b)` world positions).
    pub tile_links: Vec<[Vec3; 2]>,
    /// Active agent path polylines `(agent_pos, waypoints)`.
    pub agent_paths: Vec<Vec<Vec3>>,
}

/// Trait allowing gameplay crates (`game_world`, `game_camp`) to query nav paths and tile revisions
/// without coupling to runtime streaming or tile scheduling.
pub trait NavQuery: Sync {
    /// Computes world-space path waypoints from `from` to `to` along the cached navmesh.
    /// Returns `None` if endpoints are outside cached tiles or disconnected.
    fn find_path(&self, from: Vec3, to: Vec3) -> Option<Vec<Vec3>>;

    /// Returns true if any cached navmesh tile currently covers `pos` horizontally.
    fn has_tile_at(&self, pos: Vec3) -> bool;

    /// Monotonic revision bumped whenever tiles are added, rebuilt, or evicted.
    fn revision(&self) -> u64;

    /// Accesses shared follower/path config.
    fn config(&self) -> &NavConfig;
}

/// Manages cached per-tile `landmass` islands, time-sliced/queued rebuilds, and path queries.
pub struct NavSystem {
    config: NavConfig,
    archipelago: Archipelago<RotlandCoords>,
    islands: HashMap<NavTileCoord, IslandId>,
    dirty_queue: VecDeque<NavTileCoord>,
    dirty_set: HashSet<NavTileCoord>,
    pending_tiles: HashSet<NavTileCoord>,
    /// Tiles whose latest build was applied, including tiles that produced no walkable mesh.
    /// Kept so `update_focus` does not request them again every frame.
    built_tiles: HashSet<NavTileCoord>,
    /// Tiles changed while outside the active radius: not built yet, but requested by
    /// `update_focus` once the player walks near them.
    deferred_dirty: HashSet<NavTileCoord>,
    tile_revisions: HashMap<NavTileCoord, u64>,
    revision: u64,
    next_tile_revision: u64,
    last_focus_tile: Option<NavTileCoord>,
    /// Exact focus position of the last `update_focus`, used to decide whether a dirty tile
    /// is close enough to queue now.
    last_focus: Option<Vec3>,
    active_paths: Vec<Vec<Vec3>>,
}

impl NavSystem {
    /// Creates an empty nav system configured from `cfg`.
    pub fn new(cfg: NavConfig) -> Self {
        let mut opts = ArchipelagoOptions::<RotlandCoords>::from_agent_radius(cfg.agent_radius_m);
        opts.point_sample_distance = cfg.point_sample_distance();
        Self {
            config: cfg,
            archipelago: Archipelago::new(opts),
            islands: HashMap::new(),
            dirty_queue: VecDeque::new(),
            dirty_set: HashSet::new(),
            pending_tiles: HashSet::new(),
            built_tiles: HashSet::new(),
            deferred_dirty: HashSet::new(),
            tile_revisions: HashMap::new(),
            revision: 1,
            next_tile_revision: 1,
            last_focus_tile: None,
            last_focus: None,
            active_paths: Vec::new(),
        }
    }

    pub fn config(&self) -> &NavConfig {
        &self.config
    }

    pub fn dirty_count(&self) -> usize {
        self.dirty_queue.len()
    }

    /// Ensures all tiles within `active_radius_m` of `focus` exist (or are queued) and evicts tiles
    /// further than `keep_radius_m`. Returns newly queued/prioritized dirty tiles.
    /// Does nothing while the focus stays in the same tile: that set cannot change by itself.
    pub fn update_focus(&mut self, focus: Vec3) {
        self.last_focus = Some(focus);
        let center_tile = world_to_tile(focus, &self.config);
        if self.last_focus_tile == Some(center_tile) {
            return;
        }
        self.last_focus_tile = Some(center_tile);
        let reach = (self.config.active_radius_m / self.config.tile_size_m).ceil() as i32;
        let active_r2 = self.config.active_radius_m * self.config.active_radius_m;
        let keep_r2 = self.config.keep_radius_m * self.config.keep_radius_m;

        let evict: Vec<NavTileCoord> = self
            .islands
            .keys()
            .copied()
            .filter(|&coord| {
                let c = tile_center(coord, &self.config);
                let dx = c[0] - focus.x;
                let dz = c[1] - focus.z;
                dx * dx + dz * dz > keep_r2
            })
            .collect();
        // Tiles built to nothing have no island: forget them too once far away, so the set stays small.
        self.built_tiles.retain(|&coord| {
            let c = tile_center(coord, &self.config);
            let (dx, dz) = (c[0] - focus.x, c[1] - focus.z);
            dx * dx + dz * dz <= keep_r2
        });
        // Deferred changes further than `keep_radius_m` will be requested as missing anyway
        // (their island is evicted), so forget them to keep the set small.
        self.deferred_dirty.retain(|&coord| {
            let c = tile_center(coord, &self.config);
            let (dx, dz) = (c[0] - focus.x, c[1] - focus.z);
            dx * dx + dz * dz <= keep_r2
        });
        if !evict.is_empty() {
            for coord in evict {
                if let Some(id) = self.islands.remove(&coord) {
                    self.archipelago.remove_island(id);
                }
                // Far away again: forget the build so it is rebuilt on return.
                self.built_tiles.remove(&coord);
            }
            self.archipelago.update(0.0);
            self.revision = self.revision.wrapping_add(1);
        }

        let mut missing = Vec::new();
        for dz in -reach..=reach {
            for dx in -reach..=reach {
                let coord = (center_tile.0 + dx, center_tile.1 + dz);
                // A deferred tile has an outdated island (or none): it must be rebuilt.
                let deferred = self.deferred_dirty.contains(&coord);
                if !deferred
                    && (self.islands.contains_key(&coord)
                        || self.dirty_set.contains(&coord)
                        || self.pending_tiles.contains(&coord)
                        || self.built_tiles.contains(&coord))
                {
                    continue;
                }
                let c = tile_center(coord, &self.config);
                let dist2 = (c[0] - focus.x).powi(2) + (c[1] - focus.z).powi(2);
                if dist2 <= active_r2 {
                    missing.push((dist2, coord));
                }
            }
        }
        missing.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (_, coord) in missing {
            self.deferred_dirty.remove(&coord);
            self.enqueue_dirty(coord);
        }
    }

    /// Marks one tile dirty (e.g. a door opened/closed, plank broke, tree felled, car parked).
    pub fn mark_tile_dirty(&mut self, coord: NavTileCoord) {
        self.enqueue_dirty(coord);
    }

    /// Marks every tile overlapping the world XZ AABB `[min_xz..max_xz]` plus border margin as dirty.
    pub fn mark_bounds_dirty(&mut self, min_xz: [f32; 2], max_xz: [f32; 2]) {
        let pad = self.config.border_margin_m();
        let tmin = world_to_tile(Vec3::new(min_xz[0] - pad, 0.0, min_xz[1] - pad), &self.config);
        let tmax = world_to_tile(Vec3::new(max_xz[0] + pad, 0.0, max_xz[1] + pad), &self.config);
        for tz in tmin.1..=tmax.1 {
            for tx in tmin.0..=tmax.0 {
                self.enqueue_dirty((tx, tz));
            }
        }
    }

    /// True when `coord` is close enough to the last focus to be worth building now:
    /// within `active_radius_m` plus one tile (covers a focus moving inside its tile).
    fn within_active_plus_tile(&self, coord: NavTileCoord) -> bool {
        let Some(focus) = self.last_focus else {
            // No focus known yet (startup warm-up, tests): keep the old queue-everything behavior.
            return true;
        };
        let c = tile_center(coord, &self.config);
        let reach = self.config.active_radius_m + self.config.tile_size_m;
        (c[0] - focus.x).powi(2) + (c[1] - focus.z).powi(2) <= reach * reach
    }

    fn enqueue_dirty(&mut self, coord: NavTileCoord) {
        // Any change invalidates a finished build, so a later `update_focus` may request it again.
        self.built_tiles.remove(&coord);
        if !self.within_active_plus_tile(coord) {
            self.defer_dirty(coord);
            return;
        }
        self.deferred_dirty.remove(&coord);
        if !self.dirty_set.insert(coord) {
            // Already waiting in the queue: its build will read the latest world, no new revision.
            return;
        }
        let rev = self.next_tile_revision;
        self.next_tile_revision = self.next_tile_revision.wrapping_add(1);
        self.tile_revisions.insert(coord, rev);
        self.dirty_queue.push_back(coord);
    }

    /// Remembers a change outside the active radius without building it now. The island is
    /// dropped only outside `keep_radius_m` (it would be evicted anyway); inside that band
    /// `update_focus` uses `deferred_dirty` to rebuild the tile when the player comes near.
    fn defer_dirty(&mut self, coord: NavTileCoord) {
        let Some(focus) = self.last_focus else {
            return;
        };
        let c = tile_center(coord, &self.config);
        let dist2 = (c[0] - focus.x).powi(2) + (c[1] - focus.z).powi(2);
        if dist2 > self.config.keep_radius_m * self.config.keep_radius_m {
            if let Some(id) = self.islands.remove(&coord) {
                self.archipelago.remove_island(id);
                self.archipelago.update(0.0);
                self.revision = self.revision.wrapping_add(1);
            }
            self.deferred_dirty.remove(&coord);
            return;
        }
        self.deferred_dirty.insert(coord);
    }

    /// Puts a popped tile back at the front of the queue without reserving a new revision
    /// (used when a frame's gather budget runs out before the tile was sent to the worker).
    pub fn requeue_dirty(&mut self, coord: NavTileCoord) {
        self.pending_tiles.remove(&coord);
        if self.dirty_set.insert(coord) {
            self.dirty_queue.push_front(coord);
        }
    }

    /// Pops up to `max_take` dirty tiles closest to `focus`, reserving their latest revision numbers.
    /// Tiles already being built stay in the queue so one tile is never built twice at once.
    pub fn pop_dirty_batch(&mut self, focus: Vec3, max_take: usize) -> Vec<(NavTileCoord, u64)> {
        if self.dirty_queue.is_empty() || max_take == 0 {
            return Vec::new();
        }
        let mut all: Vec<NavTileCoord> = self.dirty_queue.drain(..).collect();
        all.sort_by(|&a, &b| {
            let ca = tile_center(a, &self.config);
            let cb = tile_center(b, &self.config);
            let da = (ca[0] - focus.x).powi(2) + (ca[1] - focus.z).powi(2);
            let db = (cb[0] - focus.x).powi(2) + (cb[1] - focus.z).powi(2);
            da.total_cmp(&db)
        });

        let mut out = Vec::with_capacity(max_take.min(all.len()));
        for coord in all {
            if out.len() < max_take && !self.pending_tiles.contains(&coord) {
                self.dirty_set.remove(&coord);
                self.pending_tiles.insert(coord);
                let rev = self.tile_revisions.get(&coord).copied().unwrap_or(0);
                out.push((coord, rev));
            } else {
                self.dirty_queue.push_back(coord);
            }
        }
        out
    }

    /// Synchronously builds queued dirty tiles within `max_builds` and `max_ms` time slice.
    /// Returns how many tiles were built this call.
    pub fn step_sync_budget(
        &mut self,
        focus: Vec3,
        max_builds: usize,
        max_ms: f32,
        mut gather_input: impl FnMut(NavTileCoord, &NavConfig) -> NavInputMesh,
    ) -> usize {
        if self.dirty_queue.is_empty() || max_builds == 0 {
            return 0;
        }
        let started = Instant::now();
        let mut built_tiles = Vec::new();

        for _ in 0..max_builds {
            if !built_tiles.is_empty() && started.elapsed().as_secs_f32() * 1000.0 >= max_ms {
                break;
            }
            let batch = self.pop_dirty_batch(focus, 1);
            let Some((coord, rev)) = batch.into_iter().next() else {
                break;
            };
            let input = gather_input(coord, &self.config);
            let mesh = build_tile_navmesh(coord, &self.config, &input);
            built_tiles.push(BuiltNavTile {
                coord,
                revision: rev,
                mesh,
            });
        }

        let count = built_tiles.len();
        if count > 0 {
            self.apply_built_tiles(built_tiles);
        }
        count
    }

    /// Applies one or more finished tile builds into `Archipelago` and links seams.
    pub fn apply_built_tiles(&mut self, built: Vec<BuiltNavTile>) {
        if built.is_empty() {
            return;
        }
        let mut changed = false;
        for tile in built {
            self.pending_tiles.remove(&tile.coord);
            let latest_rev = self.tile_revisions.get(&tile.coord).copied().unwrap_or(0);
            if tile.revision != 0 && tile.revision < latest_rev {
                // Superseded by a newer invalidation; skip stale geometry so fresh queued job wins.
                if self.dirty_set.insert(tile.coord) {
                    self.dirty_queue.push_back(tile.coord);
                }
                continue;
            }
            // Record even an empty result: the tile must not be requested again every frame.
            self.built_tiles.insert(tile.coord);
            if let Some(old_id) = self.islands.remove(&tile.coord) {
                self.archipelago.remove_island(old_id);
                changed = true;
            }
            if let Some(valid_mesh) = tile.mesh {
                let island = Island::new(Transform::default(), Arc::new(valid_mesh));
                let id = self.archipelago.add_island(island);
                self.islands.insert(tile.coord, id);
                changed = true;
            }
        }
        if changed {
            self.archipelago.update(0.0);
            self.revision = self.revision.wrapping_add(1);
        }
    }

    /// Replaces the current frame's active agent paths displayed when F1 nav view is toggled on.
    pub fn set_active_paths(&mut self, paths: Vec<Vec<Vec3>>) {
        self.active_paths = paths;
    }

    /// Extracts navmesh edges and active agent polylines for F1 debug rendering.
    pub fn debug_snapshot(&self) -> NavDebugSnapshot {
        struct Collector {
            boundary: Vec<[Vec3; 2]>,
            interior: Vec<[Vec3; 2]>,
            links: Vec<[Vec3; 2]>,
        }
        impl DebugDrawer<RotlandCoords> for Collector {
            fn add_point(&mut self, _: PointType, _: [f32; 3]) {}
            fn add_line(&mut self, kind: LineType, line: [[f32; 3]; 2]) {
                let seg = [Vec3::from_array(line[0]), Vec3::from_array(line[1])];
                match kind {
                    LineType::BoundaryEdge => self.boundary.push(seg),
                    LineType::ConnectivityEdge => self.interior.push(seg),
                    LineType::BoundaryLink => self.links.push(seg),
                    _ => {}
                }
            }
            fn add_triangle(&mut self, _: TriangleType, _: [[f32; 3]; 3]) {}
        }

        let mut collector = Collector {
            boundary: Vec::new(),
            interior: Vec::new(),
            links: Vec::new(),
        };
        let _ = draw_archipelago_debug(&self.archipelago, &mut collector);
        NavDebugSnapshot {
            boundary_edges: collector.boundary,
            interior_edges: collector.interior,
            tile_links: collector.links,
            agent_paths: self.active_paths.clone(),
        }
    }
}

impl NavQuery for NavSystem {
    fn find_path(&self, from: Vec3, to: Vec3) -> Option<Vec<Vec3>> {
        let spd = self.config.point_sample_distance();
        let start = self.archipelago.sample_point(from.to_array(), &spd).ok()?;
        let end = self.archipelago.sample_point(to.to_array(), &spd).ok()?;
        let steps = self
            .archipelago
            .find_path(&start, &end, &HashMap::new(), PermittedAnimationLinks::All)
            .ok()?;

        let mut out = Vec::with_capacity(steps.len());
        for step in steps {
            match step {
                PathStep::Waypoint(pt) => out.push(Vec3::from_array(pt)),
                PathStep::AnimationLink {
                    start_point,
                    end_point,
                    ..
                } => {
                    out.push(Vec3::from_array(start_point));
                    out.push(Vec3::from_array(end_point));
                }
            }
        }
        Some(out)
    }

    fn has_tile_at(&self, pos: Vec3) -> bool {
        let coord = world_to_tile(pos, &self.config);
        self.islands.contains_key(&coord)
    }

    fn revision(&self) -> u64 {
        self.revision
    }

    fn config(&self) -> &NavConfig {
        &self.config
    }
}
