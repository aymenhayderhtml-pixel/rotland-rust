//! Runtime navmesh integration: time-sliced / background tile rebuilding from world terrain
//! and `PhysicsWorld` colliders, dynamic door opening, and F1 debug path collection.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::JoinHandle;

use game::nav::{
    build_tile_navmesh, world_to_tile, BuiltNavTile, NavConfig, NavDebugSnapshot, NavInputMesh,
    NavSystem, NavTileCoord,
};
use game::TreeFelling;
use glam::{IVec2, Vec3};
use physics::{ColliderHandle, PhysicsWorld, CHUNK_SIZE};
use world::WorldGenerator;

use crate::app::frame_input::build_mode::{self, BuildModeState};
use crate::app::state::ActorsState;
use crate::car_solid::ParkedCarSolids;
use crate::nav_gather::gather_tile_input;
use crate::streaming::Streamer;

#[cfg(test)]
#[path = "nav_play_tests.rs"]
mod tests;

struct WorkerRequest {
    coord: NavTileCoord,
    revision: u64,
    config: NavConfig,
    input: NavInputMesh,
}

struct NavWorker {
    tx: Sender<WorkerRequest>,
    rx: Receiver<BuiltNavTile>,
    in_flight: usize,
    _handle: JoinHandle<()>,
}

impl NavWorker {
    fn spawn() -> Option<Self> {
        let (req_tx, req_rx) = mpsc::channel::<WorkerRequest>();
        let (res_tx, res_rx) = mpsc::channel::<BuiltNavTile>();
        let handle = std::thread::Builder::new()
            .name("nav-builder".to_string())
            .spawn(move || {
                while let Ok(req) = req_rx.recv() {
                    let mesh = build_tile_navmesh(req.coord, &req.config, &req.input);
                    let _ = res_tx.send(BuiltNavTile {
                        coord: req.coord,
                        revision: req.revision,
                        mesh,
                    });
                }
            })
            .ok()?;
        Some(Self {
            tx: req_tx,
            rx: res_rx,
            in_flight: 0,
            _handle: handle,
        })
    }
}

/// Runtime owner of `NavSystem`, tile dirty-tracking, and optional background worker thread.
pub struct NavPlay {
    pub system: NavSystem,
    worker: Option<NavWorker>,
    last_chunks: HashSet<IVec2>,
    last_felled: usize,
    last_parts: HashMap<u32, (Vec3, f32, bool, u32)>,
    last_cars: HashMap<String, (Vec3, f32)>,
    last_collider_count: usize,
}

impl Default for NavPlay {
    fn default() -> Self {
        Self::new()
    }
}

impl NavPlay {
    pub fn new() -> Self {
        Self {
            system: NavSystem::new(NavConfig::from_repo()),
            worker: None,
            last_chunks: HashSet::new(),
            last_felled: 0,
            last_parts: HashMap::new(),
            last_cars: HashMap::new(),
            last_collider_count: 0,
        }
    }

    /// Updates dirty tiles around `focus`, applies completed background tiles, and schedules rebuilds
    /// deterministically on `--fixed-dt` runs or via a background thread in normal play.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        focus: Vec3,
        world_gen: Option<&WorldGenerator>,
        streamer: Option<&Streamer>,
        physics: &PhysicsWorld,
        trees: &TreeFelling,
        build_mode: &BuildModeState,
        car_solids: &ParkedCarSolids,
    ) {
        self.drain_worker();
        // Focus first: dirty marks from newly loaded chunks can then tell near tiles (queued)
        // from far ones (deferred until the player walks near).
        self.system.update_focus(focus);
        self.track_world_changes(focus, streamer, physics, trees, build_mode, car_solids);

        let skip_leaves = unboarded_door_leaves(build_mode);
        let deterministic = streamer.is_none_or(|s| s.deterministic);
        if deterministic {
            let max_builds = self.system.config().max_sync_tile_builds_per_frame;
            let max_ms = self.system.config().max_tile_build_time_ms;
            self.system.step_sync_budget(focus, max_builds, max_ms, |coord, cfg| {
                gather_tile_input(coord, cfg, world_gen, physics, &skip_leaves)
            });
            return;
        }

        if self.worker.is_none() {
            self.worker = NavWorker::spawn();
        }
        let Some(worker) = self.worker.as_mut() else {
            let max_builds = self.system.config().max_sync_tile_builds_per_frame;
            let max_ms = self.system.config().max_tile_build_time_ms;
            self.system.step_sync_budget(focus, max_builds, max_ms, |coord, cfg| {
                gather_tile_input(coord, cfg, world_gen, physics, &skip_leaves)
            });
            return;
        };

        // Keep up to 2 tiles queued in the background worker so main thread never hitches.
        // new: DECISIONS 2026-12-06
        let cap = 2usize.saturating_sub(worker.in_flight);
        if cap == 0 {
            return;
        }
        let cfg = self.system.config().clone();
        let budget_ms = cfg.max_gather_time_ms;
        let started = std::time::Instant::now();
        let mut sent = 0usize;
        while sent < cap {
            let Some((coord, rev)) = self.system.pop_dirty_batch(focus, 1).into_iter().next() else {
                break;
            };
            // Gathering a tile cannot be interrupted, so one gather may overshoot the budget;
            // the check stops any further gather in the same frame.
            if sent > 0 && started.elapsed().as_secs_f32() * 1000.0 >= budget_ms {
                self.system.requeue_dirty(coord);
                break;
            }
            let input = gather_tile_input(coord, &cfg, world_gen, physics, &skip_leaves);
            if worker
                .tx
                .send(WorkerRequest {
                    coord,
                    revision: rev,
                    config: cfg.clone(),
                    input,
                })
                .is_ok()
            {
                worker.in_flight += 1;
                sent += 1;
            } else {
                self.system.requeue_dirty(coord);
                break;
            }
        }
    }

    /// Synchronously builds tiles within `radius_m` of `focus` (used on scene startup so `--shot`
    /// and headless tests start with valid local navmesh).
    pub fn warm_around(
        &mut self,
        focus: Vec3,
        radius_m: f32,
        world_gen: Option<&WorldGenerator>,
        physics: &PhysicsWorld,
        build_mode: &BuildModeState,
    ) {
        let skip_leaves = unboarded_door_leaves(build_mode);
        let center = world_to_tile(focus, self.system.config());
        let steps = (radius_m / self.system.config().tile_size_m).ceil() as i32;
        for dz in -steps..=steps {
            for dx in -steps..=steps {
                self.system.mark_tile_dirty((center.0 + dx, center.1 + dz));
            }
        }
        while self.system.dirty_count() > 0 {
            self.system.step_sync_budget(focus, 8, 500.0, |coord, cfg| {
                gather_tile_input(coord, cfg, world_gen, physics, &skip_leaves)
            });
        }
    }

    /// Refreshes active agent polylines and extracts F1 debug lines when `nav_paths` view is on.
    pub fn fill_debug_snapshot(
        &mut self,
        actors: &ActorsState,
        companions: Option<&game::guild::companion::CompanionSquad>,
        out: &mut NavDebugSnapshot,
    ) {
        let mut paths = Vec::new();
        if let Some(dog_view) = actors.dogs.as_ref()
            && let Some(dog) = dog_view.sim.dog()
            && let Some(poly) = dog.active_nav_path()
        {
            paths.push(poly);
        }
        if let Some(squad) = companions {
            squad.active_nav_paths(&mut paths);
        }
        if let Some(camp) = actors.camp_npcs.as_ref() {
            camp.director.active_nav_paths(&mut paths);
        }
        self.system.set_active_paths(paths);
        *out = self.system.debug_snapshot();
    }

    fn drain_worker(&mut self) {
        let Some(worker) = self.worker.as_mut() else {
            return;
        };
        let mut ready = Vec::new();
        while let Ok(tile) = worker.rx.try_recv() {
            worker.in_flight = worker.in_flight.saturating_sub(1);
            ready.push(tile);
        }
        if !ready.is_empty() {
            self.system.apply_built_tiles(ready);
        }
    }

    fn track_world_changes(
        &mut self,
        focus: Vec3,
        streamer: Option<&Streamer>,
        physics: &PhysicsWorld,
        trees: &TreeFelling,
        build_mode: &BuildModeState,
        car_solids: &ParkedCarSolids,
    ) {
        if let Some(st) = streamer {
            let current: HashSet<IVec2> = st.chunks.keys().copied().collect();
            for &c in current.symmetric_difference(&self.last_chunks) {
                let min_x = c.x as f32 * CHUNK_SIZE;
                let min_z = c.y as f32 * CHUNK_SIZE;
                self.system
                    .mark_bounds_dirty([min_x, min_z], [min_x + CHUNK_SIZE, min_z + CHUNK_SIZE]);
            }
            self.last_chunks = current;
        }

        let felled = trees.fallen.len();
        if felled != self.last_felled {
            self.last_felled = felled;
            // new: DECISIONS 2026-12-06 (refresh local 12 m around felling spot)
            self.system
                .mark_bounds_dirty([focus.x - 12.0, focus.z - 12.0], [focus.x + 12.0, focus.z + 12.0]);
        }

        let mut next_parts = HashMap::with_capacity(build_mode.base.parts.len());
        for part in &build_mode.base.parts {
            let state = (part.position, part.yaw, part.door_open, part.boards);
            if self.last_parts.get(&part.id) != Some(&state) {
                // new: DECISIONS 2026-12-06 (dirty 3 m pad around changed build part / door / breach)
                self.system.mark_bounds_dirty(
                    [part.position.x - 3.0, part.position.z - 3.0],
                    [part.position.x + 3.0, part.position.z + 3.0],
                );
            }
            next_parts.insert(part.id, state);
        }
        for (&old_id, &(pos, _, _, _)) in &self.last_parts {
            if !next_parts.contains_key(&old_id) {
                self.system
                    .mark_bounds_dirty([pos.x - 3.0, pos.z - 3.0], [pos.x + 3.0, pos.z + 3.0]);
            }
        }
        self.last_parts = next_parts;

        let mut next_cars = HashMap::new();
        for (id, pos, yaw) in car_solids.positions_iter() {
            let moved = self
                .last_cars
                .get(id)
                .is_none_or(|&(op, oy)| op.distance_squared(pos) > 0.25 || (oy - yaw).abs() > 0.05);
            if moved {
                // new: DECISIONS 2026-12-06 (4 m car footprint pad)
                self.system
                    .mark_bounds_dirty([pos.x - 4.0, pos.z - 4.0], [pos.x + 4.0, pos.z + 4.0]);
            }
            next_cars.insert(id.to_string(), (pos, yaw));
        }
        for (old_id, (pos, _)) in &self.last_cars {
            if !next_cars.contains_key(old_id) {
                self.system
                    .mark_bounds_dirty([pos.x - 4.0, pos.z - 4.0], [pos.x + 4.0, pos.z + 4.0]);
            }
        }
        self.last_cars = next_cars;

        let col_count = physics.collider_count();
        if self.last_collider_count == 0 && col_count > 0 && streamer.is_none() {
            self.system
                .mark_bounds_dirty([focus.x - 32.0, focus.z - 32.0], [focus.x + 32.0, focus.z + 32.0]);
        }
        self.last_collider_count = col_count;
    }
}

/// Returns the `ColliderHandle`s of closed unboarded doors so navmesh keeps them passable.
pub fn unboarded_door_leaves(build_mode: &BuildModeState) -> HashSet<ColliderHandle> {
    let mut skip = HashSet::new();
    for part in &build_mode.base.parts {
        if part.part == "wall_door"
            && !part.door_open
            && part.boards == 0
            && let Some(&h) = build_mode.door_leaf_colliders.get(&part.id)
        {
            skip.insert(h);
        }
    }
    skip
}

/// Swings open closed unboarded doors (`boards == 0`) when the dog, a companion, or a camp
/// survivor approaches within `door_open_reach_m`, syncing physics colliders right away.
pub fn open_unboarded_doors_for_positions(
    reach_m: f32,
    agents: &[Vec3],
    build_mode: &mut BuildModeState,
    physics: &mut PhysicsWorld,
    pack: Option<&pack::ModelPack>,
) -> bool {
    if agents.is_empty() {
        return false;
    }
    let reach2 = reach_m * reach_m;
    let mut opened = false;
    for part in &mut build_mode.base.parts {
        if part.part != "wall_door" || part.door_open || part.boards > 0 {
            continue;
        }
        let near = agents.iter().any(|&a| {
            let dx = a.x - part.position.x;
            let dz = a.z - part.position.z;
            // new: DECISIONS 2026-12-06 (same floor level within 2.2 m vertical tolerance)
            dx * dx + dz * dz <= reach2 && (a.y - part.position.y).abs() < 2.2
        });
        if near {
            part.door_open = true;
            opened = true;
        }
    }
    if opened && let Some(p) = pack {
        build_mode::sync_colliders(build_mode, physics, p);
    }
    opened
}

/// Collects active positions of dogs, squad companions, and camp survivors and opens nearby doors.
pub fn open_unboarded_doors_for_actors(
    reach_m: f32,
    actors: &ActorsState,
    companions: Option<&game::guild::companion::CompanionSquad>,
    build_mode: &mut BuildModeState,
    physics: &mut PhysicsWorld,
    pack: Option<&pack::ModelPack>,
) -> bool {
    let mut positions = Vec::new();
    if let Some(d) = actors.dogs.as_ref().and_then(|dv| dv.sim.dog())
        && !d.is_dead()
    {
        positions.push(d.position());
    }
    if let Some(sq) = companions {
        for d in sq.draws() {
            positions.push(d.position);
        }
    }
    if let Some(npcs) = actors.camp_npcs.as_ref() {
        for r in npcs.director.residents() {
            if r.visible {
                positions.push(r.position);
            }
        }
    }
    open_unboarded_doors_for_positions(reach_m, &positions, build_mode, physics, pack)
}
