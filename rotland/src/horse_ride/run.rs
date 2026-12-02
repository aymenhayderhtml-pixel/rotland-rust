//! The `--horse=ride` scripted run (R52-07a, item 11). Test setup only: a wild horse near the player
//! is tamed, given a saddle from the bag, and the player stands beside it. Then REAL keys drive the
//! route: E to mount, W (and A/D to steer) towards the nearest town, W + Shift for the last 150 m,
//! E to get off at 25 m from the town centre. The run prints its stats and a PASS or FAIL.

use game::horses::ride::RideConfig;
use glam::{Vec2, Vec3};

use super::motion::water_depth;
use crate::horse_view::HorseSim;

/// The run is given this long to reach the town (s).
// new: DECISIONS 2026-12-02 (scripted ride run time limit, the brief's 300 s)
pub const LIMIT_S: f32 = 300.0;
/// Reaching this close to the town centre passes (m).
// new: DECISIONS 2026-12-02 (scripted ride run arrival distance, the brief's 25 m)
pub const ARRIVE_M: f32 = 25.0;
/// The gallop starts this far from the town centre (m).
// new: DECISIONS 2026-12-02 (scripted ride run: gallop for the last 150 m)
pub const GALLOP_FROM_M: f32 = 150.0;
/// A jump bigger than this in one frame is a teleport (m). A gallop frame is about 0.15 m.
// new: DECISIONS 2026-12-02 (teleport check: far bigger than any ridden frame)
pub const TELEPORT_M: f32 = 5.0;
/// The run gives up when the horse gets no closer for this long (s).
// new: DECISIONS 2026-12-02 (scripted ride run gives up when stuck)
pub const STUCK_S: f32 = 20.0;
/// How much closer the horse must get in `STUCK_S` to count as moving (m).
// new: DECISIONS 2026-12-02 (scripted ride run progress needed to count as moving)
pub const PROGRESS_M: f32 = 2.0;
/// A turn smaller than this (rad, about 3 degrees) is not steered.
// new: DECISIONS 2026-12-02 (scripted steering dead zone)
pub const STEER_DEAD_RAD: f32 = 0.05;
/// A trotting horse slower than this (m/s) for `STALL_S` is stuck on something; the route then steps round it.
// new: DECISIONS 2026-12-02 (scripted route: a stuck horse steps round the obstacle)
pub const STALL_MPS: f32 = 0.5;
/// How long the horse must be stuck before the route steps round (s), and for how long (s).
// new: DECISIONS 2026-12-02 (scripted route: stuck time before stepping round)
pub const STALL_S: f32 = 1.0;
// new: DECISIONS 2026-12-02 (scripted route: how long a step round lasts)
pub const AVOID_S: f32 = 2.5;
/// The mount is pressed again every this many seconds until the rider is up.
// new: DECISIONS 2026-12-02 (scripted mount: press E again while not up)
pub const MOUNT_RETRY_S: f32 = 1.5;
/// The mount gives up after this long (s).
// new: DECISIONS 2026-12-02 (scripted mount time limit)
pub const MOUNT_LIMIT_S: f32 = 10.0;

/// What the run is doing now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    Mount,
    Trot,
    Gallop,
    GetOff,
    Done,
}

/// The keys the run holds this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plan {
    pub forward: bool,
    pub sprint: bool,
    pub turn_left: bool,
    pub turn_right: bool,
    pub press_e: bool,
}

/// The numbers the run reports.
#[derive(Clone, Debug, PartialEq)]
pub struct RideStats {
    pub teleports: u32,
    pub building_frames: u32,
    pub water_frames: u32,
    pub min_stamina: f32,
    pub dismounted: bool,
    pub reached: bool,
}

impl Default for RideStats {
    fn default() -> Self {
        Self { teleports: 0, building_frames: 0, water_frames: 0, min_stamina: 100.0, dismounted: false, reached: false }
    }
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
    stall_s: f32,
    avoid_s: f32,
    avoid_left: bool,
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
            press_timer: MOUNT_RETRY_S,
            stall_s: 0.0,
            avoid_s: 0.0,
            avoid_left: true,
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

    fn enter(&mut self, phase: RunPhase) {
        self.phase = phase;
        self.phase_elapsed = 0.0;
        self.press_timer = MOUNT_RETRY_S;
    }

    /// One frame of the route: updates the stats from the horse's state, moves the phase on, and
    /// returns the keys to hold. `mounted` is true while the rider is on the horse.
    pub fn step(&mut self, dt: f32, sim: &HorseSim, mounted: bool, cfg: &RideConfig, wet: &dyn Fn(Vec3) -> (bool, bool)) -> Plan {
        if self.is_done() {
            return Plan::default();
        }
        self.elapsed += dt;
        self.phase_elapsed += dt;
        self.press_timer += dt;
        let Some(t) = sim.tamed.as_ref() else {
            self.finish(Some("the horse is gone".to_string()));
            return Plan::default();
        };
        let pos = t.position;
        if let Some(prev) = self.last_pos
            && (pos - prev).length() > TELEPORT_M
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
        if dist <= ARRIVE_M {
            self.stats.reached = true;
        }
        if dist < self.best_dist - PROGRESS_M {
            self.best_dist = dist;
            self.best_at = self.elapsed;
        }
        if self.elapsed > LIMIT_S {
            self.finish(Some(format!("did not reach the town in {LIMIT_S:.0} s")));
            return Plan::default();
        }
        if self.phase != RunPhase::Mount && !mounted && self.phase != RunPhase::GetOff {
            self.finish(Some("the rider fell off before the town".to_string()));
            return Plan::default();
        }
        if self.phase != RunPhase::Mount && self.phase != RunPhase::GetOff && self.elapsed - self.best_at > STUCK_S {
            self.finish(Some(format!("the horse made no progress for {STUCK_S:.0} s")));
            return Plan::default();
        }
        let mut plan = Plan::default();
        match self.phase {
            RunPhase::Mount => {
                if mounted {
                    self.enter(RunPhase::Trot);
                    self.best_at = self.elapsed;
                } else if self.phase_elapsed > MOUNT_LIMIT_S {
                    self.finish(Some(format!("could not mount in {MOUNT_LIMIT_S:.0} s")));
                } else if self.press_timer >= MOUNT_RETRY_S {
                    plan.press_e = true;
                    self.press_timer = 0.0;
                }
            }
            RunPhase::Trot | RunPhase::Gallop => {
                if dist <= ARRIVE_M {
                    self.enter(RunPhase::GetOff);
                } else if dist <= GALLOP_FROM_M && self.phase == RunPhase::Trot {
                    self.enter(RunPhase::Gallop);
                }
                plan.forward = true;
                plan.sprint = self.phase == RunPhase::Gallop;
                steer(&mut plan, pos, t.yaw, self.town);
                // Stuck on something: turn to one side for a while, then the other side next time
                self.stall_s = if t.speed < STALL_MPS { self.stall_s + dt } else { 0.0 };
                if self.stall_s > STALL_S && self.avoid_s <= 0.0 {
                    self.avoid_s = AVOID_S;
                    self.avoid_left = !self.avoid_left;
                    self.stall_s = 0.0;
                }
                if self.avoid_s > 0.0 {
                    self.avoid_s -= dt;
                    plan.turn_left = self.avoid_left;
                    plan.turn_right = !self.avoid_left;
                }
            }
            RunPhase::GetOff => {
                if !mounted {
                    self.stats.dismounted = true;
                    self.finish(None);
                } else if t.speed <= cfg.dismount_max_speed_mps && self.press_timer >= MOUNT_RETRY_S {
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

    /// The result lines for the console: the stats line, then `horse ride: PASS` or `horse ride: FAIL: why`.
    pub fn report(&self) -> Vec<String> {
        let verdict = verdict(&self.stats, self.elapsed, self.fail.as_deref());
        let token = if verdict.is_ok() { "PASS" } else { "FAIL" };
        let s = &self.stats;
        let stats = format!(
            "horse ride: seconds={:.1} teleports={} min_stamina={:.1} dismounted={} buildings={} water={} remaining_m={:.0} {token}",
            self.elapsed, s.teleports, s.min_stamina, s.dismounted, s.building_frames, s.water_frames, self.best_dist
        );
        let line = match verdict {
            Ok(()) => "horse ride: PASS".to_string(),
            Err(why) => format!("horse ride: FAIL: {why}"),
        };
        vec![stats, line]
    }
}

/// The verdict on a finished run: `Err` names the first rule that failed.
pub fn verdict(s: &RideStats, seconds: f32, fail: Option<&str>) -> Result<(), String> {
    if let Some(why) = fail {
        return Err(why.to_string());
    }
    if !s.reached {
        return Err(format!("did not reach the town centre within {LIMIT_S:.0} s"));
    }
    if seconds > LIMIT_S {
        return Err(format!("took {seconds:.1} s, limit {LIMIT_S:.0} s"));
    }
    if s.teleports > 0 {
        return Err(format!("the horse teleported {} time(s)", s.teleports));
    }
    if s.building_frames > 0 {
        return Err(format!("the horse was in a building for {} frame(s)", s.building_frames));
    }
    if s.water_frames > 0 {
        return Err(format!("the horse was in water for {} frame(s)", s.water_frames));
    }
    if s.min_stamina < 0.0 {
        return Err("stamina went below 0".to_string());
    }
    if !s.dismounted {
        return Err("the rider did not get off".to_string());
    }
    Ok(())
}

/// Sets the turn keys so the horse faces the town. Turning left raises the yaw, so a positive
/// angle to the town is a left turn (A).
fn steer(plan: &mut Plan, pos: Vec3, yaw: f32, town: Vec2) {
    let to = Vec2::new(town.x - pos.x, town.y - pos.z);
    if to.length_squared() < 1e-6 {
        return;
    }
    let want = (-to.x).atan2(-to.y);
    let diff = wrap_angle(want - yaw);
    plan.turn_left = diff > STEER_DEAD_RAD;
    plan.turn_right = diff < -STEER_DEAD_RAD;
}

/// An angle in -PI..PI.
pub fn wrap_angle(a: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let mut x = (a + std::f32::consts::PI).rem_euclid(tau);
    x -= std::f32::consts::PI;
    x
}

/// The building and water state at a horse position, for the stats: (indoors, standing in water).
pub fn wet_state(wgen: &world::WorldGenerator, pos: Vec3) -> (bool, bool) {
    let ground = wgen.height(pos.x, pos.z);
    let indoors = wgen.indoors(pos.x, pos.z);
    (indoors, water_depth(wgen, pos.x, pos.z, ground) > 0.0)
}

/// The nearest town centre to `from` (the run's goal), if the world has any towns.
pub fn nearest_town(wgen: &world::WorldGenerator, from: Vec2) -> Option<Vec2> {
    wgen.towns()
        .iter()
        .map(|t| t.center)
        .min_by(|a, b| a.distance(from).total_cmp(&b.distance(from)))
}
