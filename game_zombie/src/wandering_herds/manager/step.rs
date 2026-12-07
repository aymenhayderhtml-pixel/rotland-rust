use super::*;

impl MegaHerdManager {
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

        // 1. Reconcile active herds & merge back when player leaves past despawnRadiusM.
        self.reconcile_active_herds(player, alive_in_herd, &mut orders);

        // 2. Coarse far stepping (throttled every `coarseStepSeconds`).
        self.step_far_accum(dt);

        // Decay lure timer on active herds too so lures expire consistently.
        self.decay_lure_timers(dt);

        // 3. Spawn in real zombies when player is within activeRadiusM, respecting hardCap.
        self.spawn_active_herds(player, hard_cap, total_alive, ground, &mut orders);

        orders
    }

    /// Deactivates herds left behind by the player and replans them near the player.
    fn reconcile_active_herds(
        &mut self,
        player: Vec2,
        alive_in_herd: &dyn Fn(u32) -> u32,
        orders: &mut MegaHerdOrders,
    ) {
        let mut replan_ids = Vec::new();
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
    }

    /// Accumulates time and runs the coarse far step every `coarseStepSeconds`.
    fn step_far_accum(&mut self, dt: f32) {
        self.far_accum += dt.max(0.0);
        let step_s = self.cfg.coarse_step_seconds;
        while self.far_accum >= step_s {
            self.far_accum -= step_s;
            self.step_far_all(step_s);
        }
    }

    /// Counts lure timers down on active herds and clears expired or arrived lures.
    fn decay_lure_timers(&mut self, dt: f32) {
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
    }

    /// Spawns real zombies for near herds while the global cap allows.
    fn spawn_active_herds(
        &mut self,
        player: Vec2,
        hard_cap: usize,
        total_alive: usize,
        ground: &dyn Fn(f32, f32) -> f32,
        orders: &mut MegaHerdOrders,
    ) {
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
    }

    pub(super) fn step_far_all(&mut self, step_s: f32) {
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
}
