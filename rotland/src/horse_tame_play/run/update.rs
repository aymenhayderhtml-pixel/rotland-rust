use super::*;

impl TameRun {
    /// One frame of the run's decisions, from the state before this frame's input.
    pub fn update(&mut self, sim: &mut HorseSim, player: Vec3, bag: &Inventory, dt: f32) -> Plan {
        self.elapsed += dt;
        // Speed over quarter-second windows (one frame's step is too noisy to read)
        match self.speed_sample {
            None => self.speed_sample = Some((self.elapsed, player)),
            Some((t0, p0)) if self.elapsed - t0 >= SPEED_WINDOW_S => {
                let speed = flat_dist(player, p0) / (self.elapsed - t0);
                if self.phase == RunPhase::Approach {
                    self.max_speed = self.max_speed.max(speed);
                }
                self.speed_sample = Some((self.elapsed, player));
            }
            _ => {}
        }
        self.teleports = sim.tame_teleports.saturating_sub(self.teleports_at_start);
        if self.phase == RunPhase::Done {
            return Plan::default();
        }
        match self.kind {
            RunKind::Tame => self.tame_plan(sim, player, bag),
            RunKind::Home => self.home_plan(sim, player),
        }
    }

    pub(super) fn tame_plan(&mut self, sim: &mut HorseSim, player: Vec3, bag: &Inventory) -> Plan {
        self.food_left = food_count(bag, &sim.config.food_items);
        if let Some(state) = sim.tame.states.get(&self.wild_id) {
            self.trust = state.trust;
            self.feeds = state.feeds;
        }
        if sim.tamed.is_some() && matches!(self.phase, RunPhase::Approach | RunPhase::Feed) {
            self.phase = RunPhase::Follow;
            self.tame_secs = Some(self.elapsed);
            self.twin_gone = !sim.wild_uid_alive(self.wild_uid);
        }
        if self.phase == RunPhase::Follow {
            return self.follow_plan(sim, player);
        }
        if self.elapsed > RUN_LIMIT_S {
            self.finish(Some(format!("not tamed in {RUN_LIMIT_S:.0} s (trust {:.0}, feeds {})", self.trust, self.feeds)));
            return Plan::default();
        }
        let Some(horse) = sim.live_wild(self.wild_id).map(|h| h.position) else {
            self.finish(Some("the wild horse went away before it was tamed".to_string()));
            return Plan::default();
        };
        let dist = flat_dist(horse, player);
        let aim = Some(yaw_facing(Vec2::new(horse.x - player.x, horse.z - player.z)));
        if self.phase == RunPhase::Approach {
            if dist > STAND_M {
                return Plan { forward: true, crouch: true, press: false, aim };
            }
            self.phase = RunPhase::Feed;
        }
        if dist > STAND_M + 1.0 {
            self.phase = RunPhase::Approach;
            return Plan { forward: true, crouch: true, press: false, aim };
        }
        let can_eat = sim
            .tame
            .states
            .get(&self.wild_id)
            .is_some_and(|s| !s.spooked && s.eat_timer <= 0.0 && s.feed_cooldown <= 0.0);
        let press = can_eat && self.feeds < FOOD_NEEDED && self.food_left > 0;
        Plan { forward: false, crouch: true, press, aim }
    }

    pub(super) fn follow_plan(&mut self, sim: &HorseSim, player: Vec3) -> Plan {
        let Some(horse) = sim.tamed.as_ref().map(|t| t.position) else {
            self.finish(Some("the tamed horse is gone".to_string()));
            return Plan::default();
        };
        if let Some(prev) = self.last_horse {
            self.follow_m += flat_dist(prev, horse);
        }
        self.last_horse = Some(horse);
        if self.walk_dir == Vec2::ZERO {
            self.walk_dir = Vec2::new(player.x - horse.x, player.z - horse.z).normalize_or(Vec2::X);
        }
        if self.follow_m >= FOLLOW_NEED_M {
            self.finish(None);
            return Plan::default();
        }
        if self.elapsed > self.tame_secs.unwrap_or(self.elapsed) + 90.0 {
            self.finish(Some(format!("the horse followed only {:.1} m, need {FOLLOW_NEED_M:.0} m", self.follow_m)));
            return Plan::default();
        }
        Plan { forward: true, crouch: false, press: false, aim: Some(yaw_facing(self.walk_dir)) }
    }

    pub(super) fn home_plan(&mut self, sim: &HorseSim, player: Vec3) -> Plan {
        let horse = sim.tamed.as_ref().map(|t| t.position);
        let inside = box_dist(player, self.camp) <= self.clear_m;
        if let Some(h) = horse {
            self.home_gap = flat_dist(h, player);
            if inside && self.home_gap <= HOME_NEAR_M {
                self.home_secs = Some(self.elapsed);
                self.finish(None);
                return Plan::default();
            }
        }
        if self.elapsed > HOME_LIMIT_S {
            let gap = horse.map_or(f32::NAN, |h| flat_dist(h, player));
            self.finish(Some(format!(
                "not within {HOME_NEAR_M:.0} m inside the clear zone in {HOME_LIMIT_S:.0} s (player inside: {inside}, horse {gap:.1} m away, {} teleports)",
                self.teleports
            )));
            return Plan::default();
        }
        // Drop the waypoints the player has reached; the last one (the centre) is kept
        while self.waypoints.len() > 1 && flat_dist(Vec3::new(self.waypoints[0].x, 0.0, self.waypoints[0].y), player) <= WAYPOINT_REACH_M {
            self.waypoints.remove(0);
        }
        let Some(&target) = self.waypoints.first() else {
            return Plan::default();
        };
        let to = target - Vec2::new(player.x, player.z);
        Plan { forward: true, crouch: false, press: false, aim: Some(yaw_facing(to)) }
    }
}
