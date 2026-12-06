//! Manager for R80 wandering mega-herds: placement, coarse far stepping, noise lure,
//! hysteresis spawn-in / merge-back, camp safe-zone guard, HUD warnings, and save/load.

use glam::{Vec2, Vec3};

use crate::influence::Grid;

use super::config::MegaHerdConfig;
use super::route::RouteGraph;
use super::state::{
    MEGA_HERD_SAVE_VERSION, MegaHerd, MegaHerdRecord, MegaHerdSaveState, dir_from_yaw, yaw_from_dir,
};

/// Default golden angle in radians for compact herd formation offsets.
const FORMATION_ANGLE: f32 = 2.399_963; // new: DECISIONS 2026-12-06 (golden angle formation scatter)
const RNG_SEED_SALT: u64 = 0x4D45_4741_5238_3001; // new: DECISIONS 2026-12-06 (mega-herd RNG salt)

/// Spawn order emitted when a mega-herd activates or refills from virtual reserve.
#[derive(Clone, Debug, PartialEq)]
pub struct MegaHerdSpawn {
    pub herd_id: u32,
    pub positions: Vec<Vec3>,
    pub kinds: Vec<String>,
    pub target: Vec3,
    pub speed: f32,
}

/// Orders emitted each tick for `rotland/` to materialize or merge back real zombies.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MegaHerdOrders {
    pub spawns: Vec<MegaHerdSpawn>,
    pub despawn_herds: Vec<u32>,
}

/// Warning snapshot for a nearby living mega-herd.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MegaHerdWarning {
    pub herd_id: u32,
    pub position: Vec2,
    pub size: u32,
}

/// Coordinates all wandering mega-herds in a world.
#[derive(Clone, Debug)]
pub struct MegaHerdManager {
    cfg: MegaHerdConfig,
    graph: RouteGraph,
    herds: Vec<MegaHerd>,
    camp_center: Option<Vec2>,
    camp_excl_radius_m: f32,
    rng_state: u64,
    far_accum: f32,
}

impl MegaHerdManager {
    /// Deterministically initializes `cfg.herd_count` wandering mega-herds along `graph`.
    pub fn new(
        cfg: MegaHerdConfig,
        graph: RouteGraph,
        seed: u64,
        player_start: Vec2,
        camp_center: Option<Vec2>,
        safe_zone_half: f32,
    ) -> Self {
        let camp_excl_radius_m = cfg
            .min_dist_from_camp_m
            .max(safe_zone_half + cfg.camp_safe_padding_m);
        let rng_state = (seed ^ RNG_SEED_SALT) | 1;
        let mut mgr = Self {
            cfg,
            graph,
            herds: Vec::new(),
            camp_center,
            camp_excl_radius_m,
            rng_state,
            far_accum: 0.0,
        };
        mgr.populate_initial(player_start);
        mgr
    }

    pub fn config(&self) -> &MegaHerdConfig {
        &self.cfg
    }

    pub fn graph(&self) -> &RouteGraph {
        &self.graph
    }

    pub fn herds(&self) -> &[MegaHerd] {
        &self.herds
    }

    pub fn herds_mut(&mut self) -> &mut [MegaHerd] {
        &mut self.herds
    }

    pub fn camp_exclusion_radius(&self) -> f32 {
        self.camp_excl_radius_m
    }

    fn next_u32(&mut self) -> u32 {
        self.rng_state ^= self.rng_state << 13;
        self.rng_state ^= self.rng_state >> 7;
        self.rng_state ^= self.rng_state << 17;
        (self.rng_state >> 32) as u32
    }

    fn next_f32(&mut self) -> f32 {
        (self.next_u32() as f64 / (u32::MAX as f64 + 1.0)) as f32
    }

    fn populate_initial(&mut self, player_start: Vec2) {
        let node_count = self.graph.nodes().len();
        if node_count == 0 || self.cfg.herd_count == 0 {
            return;
        }
        let candidates: Vec<usize> = (0..node_count)
            .filter(|&i| {
                let p = self.graph.nodes()[i];
                let ok_camp = self
                    .camp_center
                    .is_none_or(|c| p.distance(c) >= self.camp_excl_radius_m);
                let ok_start = p.distance(player_start) >= self.cfg.min_dist_from_start_m;
                ok_camp && ok_start
            })
            .collect();
        let pool = if candidates.is_empty() {
            (0..node_count).collect()
        } else {
            candidates
        };

        let mut chosen: Vec<usize> = Vec::new();
        for herd_idx in 0..self.cfg.herd_count {
            let start_node = self.pick_spread_start(&pool, &chosen, herd_idx);
            chosen.push(start_node);
            let pos = self.graph.nodes()[start_node];
            let goal_node = self.pick_goal_from(start_node);
            let route_nodes = self
                .graph
                .shortest_path(start_node, goal_node)
                .unwrap_or_else(|| vec![start_node]);
            let route_cursor = usize::from(route_nodes.len() > 1);
            let heading = route_nodes
                .get(route_cursor)
                .and_then(|&n| self.graph.node_pos(n))
                .map_or(0.0, |next| yaw_from_dir(next - pos));
            let span = self.cfg.size_max - self.cfg.size_min + 1;
            let size = self.cfg.size_min + (self.next_u32() % span);
            let speed = self.cfg.speed_min_mps
                + self.next_f32() * (self.cfg.speed_max_mps - self.cfg.speed_min_mps);
            self.herds.push(MegaHerd {
                id: herd_idx as u32,
                position: pos,
                heading,
                speed,
                route_nodes,
                route_cursor,
                goal_node,
                lure_target: None,
                lure_timer: 0.0,
                active: false,
                virtual_reserve: size,
                spawned_real: 0,
                });
        }
    }

    fn pick_spread_start(&mut self, pool: &[usize], chosen: &[usize], herd_idx: usize) -> usize {
        let min_sep = self.cfg.min_spacing_between_herds_m;
        let nodes = self.graph.nodes();
        let spread: Vec<usize> = pool
            .iter()
            .copied()
            .filter(|&i| {
                chosen
                    .iter()
                    .all(|&c| nodes[i].distance(nodes[c]) >= min_sep)
            })
            .collect();
        let active_pool = if spread.is_empty() { pool } else { &spread };
        let offset = (self.next_u32() as usize + herd_idx * 7) % active_pool.len();
        active_pool[offset]
    }

    fn pick_goal_from(&mut self, current: usize) -> usize {
        let towns = self.graph.town_nodes();
        let candidates: Vec<usize> = if towns.len() > 1 {
            towns.iter().copied().filter(|&n| n != current).collect()
        } else {
            (0..self.graph.nodes().len()).filter(|&n| n != current).collect()
        };
        if candidates.is_empty() {
            return current;
        }
        let pick = self.next_u32() as usize % candidates.len();
        candidates[pick]
    }

    /// Feeds frame noises (shots, cars, boats, screams) and the R79 noise heat map to lure nearby herds.
    /// Noises inside the camp exclusion radius never pull a herd into the camp safe zone.
    pub fn apply_noises(&mut self, noises: &[(Vec3, f32)], noise_grid: Option<&Grid>) {
        let mut heat_peak: Option<(Vec2, f32)> = None;
        if let Some(grid) = noise_grid {
            let n = grid.cells_per_side();
            for iz in 0..n {
                for ix in 0..n {
                    let v = grid.value(ix, iz);
                    if v >= self.cfg.noise_min_heat
                        && heat_peak.is_none_or(|(_, best)| v > best)
                    {
                        heat_peak = Some((grid.cell_centre(ix, iz), v));
                    }
                }
            }
        }

        let camp_center = self.camp_center;
        let camp_excl = self.camp_excl_radius_m;
        let min_radius = self.cfg.noise_min_radius_m;
        let hear_mult = self.cfg.noise_hear_multiplier;
        let max_lure_dist = self.cfg.noise_max_lure_dist_m;
        let lure_duration = self.cfg.noise_lure_duration_s;

        for herd in &mut self.herds {
            if herd.total_size() == 0 {
                continue;
            }
            let mut best_target: Option<(Vec2, f32)> = None;
            for &(pos3, radius) in noises {
                if radius < min_radius {
                    continue;
                }
                let src = Vec2::new(pos3.x, pos3.z);
                if camp_center.is_some_and(|c| src.distance(c) < camp_excl) {
                    continue;
                }
                let hear_dist = (radius * hear_mult).min(max_lure_dist);
                let dist = herd.position.distance(src);
                if dist <= hear_dist && best_target.is_none_or(|(_, bd)| dist < bd) {
                    best_target = Some((src, dist));
                }
            }
            if best_target.is_none()
                && let Some((src, _heat)) = heat_peak
                && !camp_center.is_some_and(|c| src.distance(c) < camp_excl)
            {
                let dist = herd.position.distance(src);
                if dist <= max_lure_dist {
                    best_target = Some((src, dist));
                }
            }
            if let Some((target, _)) = best_target {
                herd.lure_target = Some(target);
                herd.lure_timer = lure_duration;
            }
        }
    }

    /// Advances far herds in coarse throttled steps and handles spawn-in / merge-back with hysteresis.
    pub fn step(
        &mut self,
        dt: f32,
        player: Vec2,
        alive_in_herd: &dyn Fn(u32) -> u32,
        hard_cap: usize,
        total_alive: usize,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> MegaHerdOrders {
        let mut orders = MegaHerdOrders::default();
        let mut replan_ids = Vec::new();

        // 1. Reconcile active herds & merge back when player leaves past despawnRadiusM.
        for herd in &mut self.herds {
            if !herd.active {
                continue;
            }
            let live = alive_in_herd(herd.id);
            herd.spawned_real = live;
            if herd.total_size() == 0 {
                herd.active = false;
                continue;
            }
            if player.distance(herd.position) > self.cfg.despawn_radius_m {
                orders.despawn_herds.push(herd.id);
                herd.virtual_reserve = herd.virtual_reserve.saturating_add(live);
                herd.spawned_real = 0;
                herd.active = false;
                replan_ids.push(herd.id);
            }
        }
        for id in replan_ids {
            self.replan_from_nearest(id);
        }

        // 2. Coarse far stepping (throttled every `coarseStepSeconds`).
        self.far_accum += dt.max(0.0);
        let step_s = self.cfg.coarse_step_seconds;
        while self.far_accum >= step_s {
            self.far_accum -= step_s;
            self.step_far_all(step_s);
        }
        // Decay lure timer on active herds too so lures expire consistently.
        for herd in &mut self.herds {
            if herd.active && herd.lure_timer > 0.0 {
                herd.lure_timer = (herd.lure_timer - dt.max(0.0)).max(0.0);
                if herd.lure_timer <= 0.0
                    || herd
                        .lure_target
                        .is_some_and(|t| herd.position.distance(t) <= self.cfg.lure_arrive_m)
                {
                    herd.lure_target = None;
                    herd.lure_timer = 0.0;
                }
            }
        }

        // 3. Spawn in real zombies when player is within activeRadiusM, respecting hardCap.
        let mut remaining_cap = hard_cap.saturating_sub(total_alive);
        for idx in 0..self.herds.len() {
            if remaining_cap == 0 {
                break;
            }
            let (id, pos, heading, speed, reserve, lure) = {
                let h = &self.herds[idx];
                (
                    h.id,
                    h.position,
                    h.heading,
                    h.speed,
                    h.virtual_reserve,
                    h.lure_target.filter(|_| h.lure_timer > 0.0),
                )
            };
            if reserve == 0 || pos.distance(player) > self.cfg.active_radius_m {
                continue;
            }
            let take = (reserve as usize).min(remaining_cap);
            if take == 0 {
                continue;
            }
            let (positions, kinds) = self.build_spawn_batch(id, pos, heading, take, ground);
            let target_2d = lure
                .or_else(|| self.waypoint_pos(&self.herds[idx]))
                .unwrap_or(pos + dir_from_yaw(heading) * self.cfg.waypoint_arrive_m);
            let clamped = self.clamp_outside_camp(target_2d);
            let target = Vec3::new(clamped.x, ground(clamped.x, clamped.y), clamped.y);
            let h = &mut self.herds[idx];
            h.virtual_reserve -= take as u32;
            h.spawned_real += take as u32;
            h.active = true;
            remaining_cap -= take;
            orders.spawns.push(MegaHerdSpawn {
                herd_id: id,
                positions,
                kinds,
                target,
                speed: if lure.is_some() {
                    speed * self.cfg.lure_speed_multiplier
                } else {
                    speed
                },
            });
        }

        orders
    }

    fn step_far_all(&mut self, step_s: f32) {
        let len = self.herds.len();
        for idx in 0..len {
            if self.herds[idx].active || self.herds[idx].total_size() == 0 {
                continue;
            }
            if self.herds[idx].is_lured() {
                let target = self.herds[idx].lure_target.unwrap();
                let speed = self.herds[idx].speed * self.cfg.lure_speed_multiplier;
                let pos = self.herds[idx].position;
                let next_pos = advance_towards(pos, target, speed * step_s);
                let clamped = self.clamp_outside_camp(next_pos);
                let h = &mut self.herds[idx];
                h.heading = yaw_from_dir(clamped - pos);
                h.position = clamped;
                h.lure_timer = (h.lure_timer - step_s).max(0.0);
                if h.lure_timer <= 0.0 || h.position.distance(target) <= self.cfg.lure_arrive_m {
                    h.lure_target = None;
                    h.lure_timer = 0.0;
                    let id = h.id;
                    self.replan_from_nearest(id);
                }
                continue;
            }

            let waypoint = self.waypoint_pos(&self.herds[idx]);
            let Some(wp) = waypoint else {
                let id = self.herds[idx].id;
                self.advance_new_goal(id);
                continue;
            };
            let pos = self.herds[idx].position;
            let dist_step = self.herds[idx].speed * step_s;
            let next_pos = advance_towards(pos, wp, dist_step);
            let clamped = self.clamp_outside_camp(next_pos);
            let h = &mut self.herds[idx];
            if clamped.distance_squared(pos) > 1e-6 {
                h.heading = yaw_from_dir(clamped - pos);
            }
            h.position = clamped;
            if h.position.distance(wp) <= self.cfg.waypoint_arrive_m {
                h.route_cursor += 1;
                if h.route_cursor >= h.route_nodes.len() {
                    let id = h.id;
                    self.advance_new_goal(id);
                }
            }
        }
    }

    fn advance_new_goal(&mut self, herd_id: u32) {
        let Some(pos) = self.herds.iter().find(|h| h.id == herd_id).map(|h| h.position) else {
            return;
        };
        let Some(start) = self.graph.nearest_node(pos) else {
            return;
        };
        let goal = self.pick_goal_from(start);
        let path = self
            .graph
            .shortest_path(start, goal)
            .unwrap_or_else(|| vec![start]);
        if let Some(h) = self.herds.iter_mut().find(|h| h.id == herd_id) {
            h.goal_node = goal;
            h.route_cursor = usize::from(path.len() > 1);
            h.route_nodes = path;
        }
    }

    fn replan_from_nearest(&mut self, herd_id: u32) {
        let Some((pos, goal_node)) = self
            .herds
            .iter()
            .find(|h| h.id == herd_id)
            .map(|h| (h.position, h.goal_node))
        else {
            return;
        };
        let Some(start) = self.graph.nearest_node(pos) else {
            return;
        };
        let goal = if start == goal_node || goal_node >= self.graph.nodes().len() {
            self.pick_goal_from(start)
        } else {
            goal_node
        };
        let path = self
            .graph
            .shortest_path(start, goal)
            .unwrap_or_else(|| vec![start]);
        if let Some(h) = self.herds.iter_mut().find(|h| h.id == herd_id) {
            h.goal_node = goal;
            h.route_cursor = usize::from(path.len() > 1);
            h.route_nodes = path;
        }
    }

    fn waypoint_pos(&self, herd: &MegaHerd) -> Option<Vec2> {
        herd.route_nodes
            .get(herd.route_cursor)
            .and_then(|&n| self.graph.node_pos(n))
    }

    fn clamp_outside_camp(&self, pos: Vec2) -> Vec2 {
        let Some(c) = self.camp_center else { return pos };
        let offset = pos - c;
        let dist = offset.length();
        if dist >= self.camp_excl_radius_m {
            return pos;
        }
        let dir = if dist > 1e-4 { offset / dist } else { Vec2::X };
        c + dir * self.camp_excl_radius_m
    }

    fn build_spawn_batch(
        &mut self,
        herd_id: u32,
        leader: Vec2,
        heading: f32,
        count: usize,
        ground: &dyn Fn(f32, f32) -> f32,
    ) -> (Vec<Vec3>, Vec<String>) {
        let fwd = dir_from_yaw(heading);
        let right = Vec2::new(-fwd.y, fwd.x);
        let column = (self.cfg.column_per_zombie_m * count as f32).max(self.cfg.spread_m);
        let mut positions = Vec::with_capacity(count);
        let mut kinds = Vec::with_capacity(count);
        let mut local_rng = ((herd_id as u64 + 1) ^ self.rng_state) | 1;
        for i in 0..count {
            let r1 = xorshift_unit(&mut local_rng);
            let r2 = xorshift_unit(&mut local_rng);
            let r3 = xorshift_unit(&mut local_rng);
            let offset = if i == 0 {
                Vec2::ZERO
            } else {
                let back = r1 * column;
                let lat = (r2 - 0.5) * self.cfg.spread_m
                    + (i as f32 * FORMATION_ANGLE).cos() * 1.5; // new: DECISIONS 2026-12-06 (formation jitter)
                -fwd * back + right * lat
            };
            let pt = self.clamp_outside_camp(leader + offset);
            positions.push(Vec3::new(pt.x, ground(pt.x, pt.y), pt.y));
            kinds.push(self.cfg.pick_kind(r3).to_string());
        }
        (positions, kinds)
    }

    /// Reconciles virtual reserve if fewer real zombies were spawned than requested (e.g. cap edge).
    pub fn reconcile_spawned(&mut self, herd_id: u32, requested: usize, actual: usize) {
        if actual < requested
            && let Some(h) = self.herds.iter_mut().find(|h| h.id == herd_id)
        {
            let diff = (requested - actual) as u32;
            h.spawned_real = h.spawned_real.saturating_sub(diff);
            h.virtual_reserve = h.virtual_reserve.saturating_add(diff);
            if h.spawned_real == 0 {
                h.active = false;
            }
        }
    }

    /// Keeps active herd centroid synced with real zombies (clamped outside camp exclusion).
    pub fn sync_active_centroid(&mut self, herd_id: u32, centroid: Vec2, heading: Option<f32>) {
        let clamped = self.clamp_outside_camp(centroid);
        if let Some(h) = self.herds.iter_mut().find(|h| h.id == herd_id) {
            h.position = clamped;
            if let Some(yaw) = heading {
                h.heading = yaw;
            }
        }
    }

    /// Current steering target `(xz, speed)` for an active herd's leader.
    pub fn leader_target(&self, herd_id: u32) -> Option<(Vec2, f32)> {
        let h = self.herds.iter().find(|h| h.id == herd_id)?;
        if let Some(target) = h.lure_target.filter(|_| h.lure_timer > 0.0) {
            return Some((self.clamp_outside_camp(target), h.speed * self.cfg.lure_speed_multiplier));
        }
        let wp = self
            .waypoint_pos(h)
            .unwrap_or(h.position + dir_from_yaw(h.heading) * self.cfg.waypoint_arrive_m);
        Some((self.clamp_outside_camp(wp), h.speed))
    }

    /// Returns living mega-herds within `warningRadiusM` of `player`, sorted nearest first.
    pub fn nearby_warnings(&self, player: Vec2) -> Vec<MegaHerdWarning> {
        let r2 = self.cfg.warning_radius_m * self.cfg.warning_radius_m;
        let mut out: Vec<MegaHerdWarning> = self
            .herds
            .iter()
            .filter(|h| h.total_size() > 0 && h.position.distance_squared(player) <= r2)
            .map(|h| MegaHerdWarning {
                herd_id: h.id,
                position: h.position,
                size: h.total_size(),
            })
            .collect();
        out.sort_by(|a, b| {
            a.position
                .distance_squared(player)
                .total_cmp(&b.position.distance_squared(player))
        });
        out
    }

    /// Exports group state for saving in `systems.extra["mega_herds"]`.
    pub fn to_save_state(&self) -> MegaHerdSaveState {
        MegaHerdSaveState {
            version: MEGA_HERD_SAVE_VERSION,
            herds: self
                .herds
                .iter()
                .map(|h| MegaHerdRecord {
                    id: h.id,
                    position: [h.position.x, h.position.y],
                    heading: h.heading,
                    size: h.total_size(),
                    speed: h.speed,
                    goal_node: h.goal_node,
                    lure_target: h.lure_target.map(|t| [t.x, t.y]),
                    lure_timer: h.lure_timer,
                })
                .collect(),
        }
    }

    /// Restores herds from a save. An empty list (e.g. default/old save) keeps initial herds.
    pub fn from_save_state(&mut self, save: &MegaHerdSaveState) {
        if save.herds.is_empty() {
            return;
        }
        self.herds = save
            .herds
            .iter()
            .map(|r| {
                let pos = self.clamp_outside_camp(Vec2::new(r.position[0], r.position[1]));
                let goal = if r.goal_node < self.graph.nodes().len() {
                    r.goal_node
                } else {
                    self.graph.nearest_node(pos).unwrap_or(0)
                };
                MegaHerd {
                    id: r.id,
                    position: pos,
                    heading: r.heading,
                    speed: r.speed.max(0.1),
                    route_nodes: Vec::new(),
                    route_cursor: 0,
                    goal_node: goal,
                    lure_target: r
                        .lure_target
                        .map(|t| self.clamp_outside_camp(Vec2::new(t[0], t[1]))),
                    lure_timer: r.lure_timer.max(0.0),
                    active: false,
                    virtual_reserve: r.size,
                    spawned_real: 0,
                }
            })
            .collect();
        let ids: Vec<u32> = self.herds.iter().map(|h| h.id).collect();
        for id in ids {
            self.replan_from_nearest(id);
        }
    }
}

fn advance_towards(pos: Vec2, target: Vec2, max_step: f32) -> Vec2 {
    let delta = target - pos;
    let dist = delta.length();
    if dist <= max_step || dist < 1e-6 {
        target
    } else {
        pos + (delta / dist) * max_step
    }
}

fn xorshift_unit(state: &mut u64) -> f32 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    (*state >> 40) as f32 / (1u64 << 24) as f32
}
