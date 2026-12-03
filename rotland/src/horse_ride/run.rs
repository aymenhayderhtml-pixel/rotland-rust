//! The `--horse=ride` scripted run (R52-07a, R52-07c). Test setup only: a wild horse near the player
//! is tamed, given a saddle from the bag, and the player stands beside it (`drive.rs`). Then REAL keys
//! drive the route: E to mount, W towards the nearest town (gallop at 80+ stamina, walk below 20),
//! steer 60 deg aside when the horse stalls, E to get off at 25 m from the town centre. The numbers
//! are in `data/horse_ride.json` under `run`. The run prints its stats and a PASS or FAIL.

use game::horses::ride::RideConfig;
use game::horses::ride_run::RunConfig;
use glam::{Vec2, Vec3};

use super::run_route::{dead_rad, route_keys, steer};
pub use super::run_route::wet_state;
pub use super::run_stats::{RideStats, verdict};
use crate::horse_view::HorseSim;

/// What the run is doing now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    Mount,
    Ride,
    GetOff,
    Done,
}

/// The keys the run holds this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plan {
    pub forward: bool,
    pub sprint: bool,
    pub walk: bool,
    pub turn_left: bool,
    pub turn_right: bool,
    pub press_e: bool,
}

/// One scripted ride run.
#[derive(Clone, Debug)]
pub struct RideRun {
    pub phase: RunPhase,
    pub elapsed: f32,
    pub phase_elapsed: f32,
    pub town: Vec2,
    pub stats: RideStats,
    pub fail: Option<String>,
    pub reported: bool,
    /// The keys for this frame, worked out last frame (`horse_ride::frame`).
    pub plan: Plan,
    last_pos: Option<Vec3>,
    best_dist: f32,
    best_at: f32,
    press_timer: f32,
    /// Where the horse was when it last counted as moving, and when (stall check).
    stall_from: Option<Vec3>,
    stall_at: f32,
    /// Steer-aside time left (s), its side (true = left) and how many steer asides ran.
    avoid_left_s: f32,
    avoid_left: bool,
    avoids: u32,
    /// The run's time limit (s), from the config on the last step.
    limit_s: f32,
    /// The planned waypoints (R52-11), the one being steered to, and whether planning was tried.
    route: Option<Vec<Vec2>>,
    wp: usize,
    route_tried: bool,
}

impl RideRun {
    /// A run that starts with the mount, towards `town`.
    pub fn new(town: Vec2) -> Self {
        Self {
            phase: RunPhase::Mount,
            elapsed: 0.0,
            phase_elapsed: 0.0,
            town,
            stats: RideStats::default(),
            fail: None,
            reported: false,
            plan: Plan::default(),
            last_pos: None,
            best_dist: f32::MAX,
            best_at: 0.0,
            // Press E at once: the first mount press is not held back
            press_timer: f32::MAX,
            stall_from: None,
            stall_at: 0.0,
            avoid_left_s: 0.0,
            avoid_left: false,
            avoids: 0,
            limit_s: RunConfig::default().limit_s,
            route: None,
            wp: 0,
            route_tried: false,
        }
    }

    /// A run that ends at once with `reason` (the setup could not start it).
    pub fn failed(reason: &str) -> Self {
        let mut run = Self::new(Vec2::ZERO);
        run.finish(Some(reason.to_string()));
        run
    }

    /// True once the run has ended (passed or failed).
    pub fn is_done(&self) -> bool {
        self.phase == RunPhase::Done
    }

    fn finish(&mut self, fail: Option<String>) {
        self.fail = fail;
        self.phase = RunPhase::Done;
    }

    /// Plans the route once, from the horse's position on the first frame. No route ends the run.
    pub fn ensure_route(&mut self, from: Vec2, plan: &dyn Fn(Vec2, Vec2) -> Option<Vec<Vec2>>) {
        if self.route_tried || self.is_done() {
            return;
        }
        self.route_tried = true;
        match plan(from, self.town) {
            Some(route) => self.route = Some(route),
            None => self.finish(Some("the planner found no walkable route to the town".to_string())),
        }
    }

    /// The point the horse steers to: the next waypoint of the planned route, or the town centre
    /// once the last waypoint is reached.
    fn aim(&mut self, pos: Vec3, reach_m: f32) -> Vec2 {
        let here = Vec2::new(pos.x, pos.z);
        let Some(route) = self.route.as_ref() else { return self.town };
        while self.wp + 1 < route.len() && here.distance(route[self.wp]) <= reach_m {
            self.wp += 1;
        }
        if self.wp + 1 == route.len() { self.town } else { route[self.wp] }
    }

    fn enter(&mut self, phase: RunPhase, mount_retry_s: f32) {
        self.phase = phase;
        self.phase_elapsed = 0.0;
        self.press_timer = mount_retry_s;
    }

    /// One frame of the route: updates the stats from the horse's state, moves the phase on, and
    /// returns the keys to hold. `mounted` is true while the rider is on the horse.
    pub fn step(&mut self, dt: f32, sim: &HorseSim, mounted: bool, cfg: &RideConfig, wet: &dyn Fn(Vec3) -> (bool, bool)) -> Plan {
        if self.is_done() {
            return Plan::default();
        }
        let run_cfg = &cfg.run;
        self.limit_s = run_cfg.limit_s;
        self.elapsed += dt;
        self.phase_elapsed += dt;
        self.press_timer += dt;
        let Some(t) = sim.tamed.as_ref() else {
            self.finish(Some("the horse is gone".to_string()));
            return Plan::default();
        };
        let pos = t.position;
        if let Some(prev) = self.last_pos
            && (pos - prev).length() > run_cfg.teleport_m
        {
            self.stats.teleports += 1;
        }
        self.last_pos = Some(pos);
        self.stats.min_stamina = self.stats.min_stamina.min(sim.ride.stamina);
        let (indoors, wet_now) = wet(pos);
        if indoors {
            self.stats.building_frames += 1;
        }
        if wet_now {
            self.stats.water_frames += 1;
        }
        let dist = Vec2::new(pos.x, pos.z).distance(self.town);
        if dist <= run_cfg.arrive_m {
            self.stats.reached = true;
        }
        if dist < self.best_dist - run_cfg.progress_m {
            self.best_dist = dist;
            self.best_at = self.elapsed;
        }
        if self.elapsed > run_cfg.limit_s {
            self.finish(Some(format!("did not reach the town in {:.0} s", run_cfg.limit_s)));
            return Plan::default();
        }
        if self.phase != RunPhase::Mount && !mounted && self.phase != RunPhase::GetOff {
            self.finish(Some("the rider fell off before the town".to_string()));
            return Plan::default();
        }
        if self.phase == RunPhase::Ride && self.elapsed - self.best_at > run_cfg.stuck_s {
            self.finish(Some(format!("the horse made no progress for {:.0} s", run_cfg.stuck_s)));
            return Plan::default();
        }
        let mut plan = Plan::default();
        match self.phase {
            RunPhase::Mount => {
                if mounted {
                    self.enter(RunPhase::Ride, run_cfg.mount_retry_s);
                    self.best_at = self.elapsed;
                    self.stall_from = Some(pos);
                    self.stall_at = self.elapsed;
                } else if self.phase_elapsed > run_cfg.mount_limit_s {
                    self.finish(Some(format!("could not mount in {:.0} s", run_cfg.mount_limit_s)));
                } else if self.press_timer >= run_cfg.mount_retry_s {
                    plan.press_e = true;
                    self.press_timer = 0.0;
                }
            }
            RunPhase::Ride => {
                if dist <= run_cfg.arrive_m {
                    self.enter(RunPhase::GetOff, run_cfg.mount_retry_s);
                } else {
                    self.ride_keys(dt, sim, cfg, &mut plan);
                }
            }
            RunPhase::GetOff => {
                if !mounted {
                    self.stats.dismounted = true;
                    self.finish(None);
                } else if t.speed <= cfg.dismount_max_speed_mps && self.press_timer >= run_cfg.mount_retry_s {
                    plan.press_e = true;
                    self.press_timer = 0.0;
                }
            }
            RunPhase::Done => {}
        }
        if self.is_done() {
            return Plan::default();
        }
        plan
    }

    /// The riding keys for one frame of the route: gait by stamina, steer to the town (or 60 deg
    /// aside while a steer aside runs), and start a steer aside when the horse stalls.
    fn ride_keys(&mut self, dt: f32, sim: &HorseSim, cfg: &RideConfig, plan: &mut Plan) {
        let run_cfg = &cfg.run;
        let Some(t) = sim.tamed.as_ref() else { return };
        let pos = t.position;
        self.check_stall(pos, cfg);
        let (sprint, walk) = route_keys(sim.ride.stamina, sim.ride.gait, run_cfg.walk_below_stamina, run_cfg.gallop_stamina);
        plan.forward = true;
        plan.sprint = sprint;
        plan.walk = walk;
        let offset = if self.avoid_left_s > 0.0 {
            self.avoid_left_s -= dt;
            let side = if self.avoid_left { 1.0 } else { -1.0 };
            side * run_cfg.avoid_deg.to_radians()
        } else {
            0.0
        };
        let target = self.aim(pos, run_cfg.waypoint_reach_m);
        let keys = steer(pos, t.yaw, target, offset, dead_rad(cfg));
        plan.turn_left = keys.turn_left;
        plan.turn_right = keys.turn_right;
    }

    /// The stall rule: a horse that moves less than `stall_m` in `stall_s` steers 60 deg aside
    /// (sides alternate, each steer aside is 1 s longer than the one before).
    fn check_stall(&mut self, pos: Vec3, cfg: &RideConfig) {
        let run_cfg = &cfg.run;
        let anchor = self.stall_from.unwrap_or(pos);
        if pos.distance(anchor) >= run_cfg.stall_m {
            self.stall_from = Some(pos);
            self.stall_at = self.elapsed;
        } else if self.elapsed - self.stall_at >= run_cfg.stall_s && self.avoid_left_s <= 0.0 {
            self.avoid_left = !self.avoid_left;
            self.avoid_left_s = run_cfg.avoid_s + run_cfg.avoid_repeat_extra_s * self.avoids as f32;
            self.avoids += 1;
            self.stall_from = Some(pos);
            self.stall_at = self.elapsed;
        }
    }

    /// The result lines for the console: the stats line, then `horse ride: PASS` or `horse ride: FAIL: why`.
    pub fn report(&self) -> Vec<String> {
        let verdict = verdict(&self.stats, self.elapsed, self.limit_s, self.fail.as_deref());
        let token = if verdict.is_ok() { "PASS" } else { "FAIL" };
        let s = &self.stats;
        let stats = format!(
            "horse ride: seconds={:.1} teleports={} min_stamina={:.1} dismounted={} buildings={} water={} remaining_m={:.0} steer_asides={} {token}",
            self.elapsed, s.teleports, s.min_stamina, s.dismounted, s.building_frames, s.water_frames, self.best_dist, self.avoids
        );
        let line = match verdict {
            Ok(()) => "horse ride: PASS".to_string(),
            Err(why) => format!("horse ride: FAIL: {why}"),
        };
        vec![stats, line]
    }
}
