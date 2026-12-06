use super::*;

impl MegaHerdManager {
    pub(super) fn populate_initial(&mut self, player_start: Vec2) {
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

    pub(super) fn pick_spread_start(&mut self, pool: &[usize], chosen: &[usize], herd_idx: usize) -> usize {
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

    pub(super) fn build_spawn_batch(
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
}
