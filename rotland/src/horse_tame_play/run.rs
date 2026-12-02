//! Test poses and the scripted runs (R51-06b): `--horse=tame` (approach, feed, walk away) and
//! `--horse=home` (walk the camp's real gate). The runs decide WHAT the player does; the driver
//! (`script_input`) turns that into real key holds, presses and mouse turns through `engine::Input`,
//! so the normal player code moves the player (real speed, crouch, collisions, E handling).
//! Only the start placement teleports the player (`place_pose`, `start_home`).

use engine::Input;
use game::horses::{HorseCoat, HorseMode, TamedHorse};
use game::items::Inventory;
use glam::{Vec2, Vec3};
use world::CampLayoutConfigData;

use super::{TestPose, flat_dist, nearest_wild};
use crate::app::state::{ActorsState, PlaySide, UiState};
use crate::horse_view::HorseSim;

/// The `--horse=tame` pass rules (the owner's 1-2 minute visit, 3 feeds, the horse follows 15 m).
// new: DECISIONS 2026-12-01 (owner choice: a taming visit of 1-2 minutes, LEAD FIXES 1)
pub const PASS_MIN_S: f32 = 60.0;
// new: DECISIONS 2026-12-01 (owner choice: a taming visit of 1-2 minutes, LEAD FIXES 1)
pub const PASS_MAX_S: f32 = 120.0;
// data: horse.json feedsNeeded (the run checks the real count in the tests)
pub const FOOD_NEEDED: u32 = 3;
/// The horse must follow the player this far for the run to pass.
// new: DECISIONS 2026-12-01 (pass rule from the R51-06b brief: the horse follows 15 m)
pub const FOLLOW_NEED_M: f32 = 15.0;
/// The run gives this much apple food at the start (more than the 3 it needs).
// new: DECISIONS 2026-12-01 (food for the scripted run: five, so a wasted feed would show)
pub const START_APPLES: u32 = 5;
/// How long the tame run may take before it gives up.
// new: DECISIONS 2026-12-01 (run time limit, a little over the 120 s pass limit)
pub const RUN_LIMIT_S: f32 = 180.0;
/// How far the crouched player stands from the horse to feed it (inside the 2.5 m feed range).
// new: DECISIONS 2026-12-01 (feed standing distance, 0.5 m inside feedRangeM)
pub const STAND_M: f32 = 2.0;
/// The distance the tame pose stands from a real horse.
// new: DECISIONS 2026-12-01 (tame pose: start 10 m from a real horse, as the brief says)
pub const POSE_DIST_M: f32 = 10.0;
/// How far from a waypoint the home walk counts as reached.
// new: DECISIONS 2026-12-01 (waypoint reach distance on the home walk)
const WAYPOINT_REACH_M: f32 = 2.0;
/// The home pass rule: within this many metres of the player, inside the camp's clear zone, in time.
// new: DECISIONS 2026-12-01 (home pass rule from the R51-06b brief: within 8 m)
pub const HOME_NEAR_M: f32 = 8.0;
/// Time limit of the home run.
// new: DECISIONS 2026-12-01 (home run time limit, from the R51-06b brief)
pub const HOME_LIMIT_S: f32 = 60.0;
/// How far outside the clear zone the home run starts.
// new: DECISIONS 2026-12-01 (home start, 40 m outside the clear zone, from the R51-06b brief)
pub const HOME_START_OUTSIDE_M: f32 = 40.0;
/// Mouse turn: camera yaw changes by `-dx * MOUSE_SENSITIVITY` (game/src/camera_rig.rs).
// data: camera_rig.rs MOUSE_SENSITIVITY 0.003
const MOUSE_SENSITIVITY: f32 = 0.003;
/// Fraction of the remaining yaw error turned each frame.
// new: DECISIONS 2026-12-01 (scripted turn gain, a smooth look at the target)
const TURN_GAIN: f32 = 0.5;
/// Most mouse pixels one frame may turn the view by.
// new: DECISIONS 2026-12-01 (most mouse pixels per frame for a scripted turn)
const TURN_MAX_PX: f32 = 300.0;
/// Window over which the player's speed is measured.
// new: DECISIONS 2026-12-01 (speed measurement window, a quarter second)
const SPEED_WINDOW_S: f32 = 0.25;
/// The id of the test tamed horse (`--horse=follow|stay`), far from every real id.
// new: DECISIONS 2026-12-01 (test tamed horse id, kept far from the wild ids)
const TEST_TAMED_ID: u64 = 1 << 50;
/// How far to the side of the player the test tamed horse stands.
// new: DECISIONS 2026-12-01 (test tamed horse side offset)
const SIDE_M: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunKind {
    Tame,
    Home,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    /// Walking up crouched from about 10 m.
    Approach,
    /// Standing crouched near the horse: E feeds it when it can eat.
    Feed,
    /// Tamed: the player walks away and the horse must follow.
    Follow,
    /// The home walk: through the camp's gate to its centre.
    Home,
    Done,
}

/// What the player does this frame: the keys and the turn. The driver turns this into input.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Plan {
    pub forward: bool,
    pub crouch: bool,
    pub press: bool,
    /// The yaw the player should face (Godot convention), or `None` to keep the current one.
    pub aim: Option<f32>,
}

/// The state of one scripted run.
#[derive(Clone, Debug)]
pub struct TameRun {
    pub kind: RunKind,
    pub elapsed: f32,
    pub phase: RunPhase,
    pub wild_id: u64,
    pub wild_uid: u64,
    pub food_start: u32,
    pub food_left: u32,
    pub tame_secs: Option<f32>,
    pub trust: f32,
    pub feeds: u32,
    pub follow_m: f32,
    pub last_horse: Option<Vec3>,
    pub walk_dir: Vec2,
    pub twin_gone: bool,
    /// Largest measured player speed while approaching crouched (m/s), and the window's start.
    pub max_speed: f32,
    pub speed_sample: Option<(f32, Vec3)>,
    /// Home run: the waypoints (the gate, then the camp centre), the camp, its clear zone, and the
    /// tamed horse's teleports when the run began.
    pub waypoints: Vec<Vec2>,
    pub camp: Vec2,
    pub clear_m: f32,
    pub teleports_at_start: u32,
    pub teleports: u32,
    pub home_secs: Option<f32>,
    pub home_gap: f32,
    /// `Some(reason)` when the run failed; `Some("")` when it passed.
    pub fail: Option<String>,
    pub reported: bool,
}

impl TameRun {
    pub fn new(wild_id: u64, wild_uid: u64, food_start: u32) -> Self {
        Self {
            kind: RunKind::Tame,
            elapsed: 0.0,
            phase: RunPhase::Approach,
            wild_id,
            wild_uid,
            food_start,
            food_left: food_start,
            tame_secs: None,
            trust: 0.0,
            feeds: 0,
            follow_m: 0.0,
            last_horse: None,
            walk_dir: Vec2::ZERO,
            twin_gone: false,
            max_speed: 0.0,
            speed_sample: None,
            waypoints: Vec::new(),
            camp: Vec2::ZERO,
            clear_m: 0.0,
            teleports_at_start: 0,
            teleports: 0,
            home_secs: None,
            home_gap: f32::INFINITY,
            fail: None,
            reported: false,
        }
    }

    /// The home run: the tamed horse is already with the player; the gate and the camp centre are
    /// the waypoints, and the clear zone is the pass area.
    pub fn home(waypoints: Vec<Vec2>, camp: Vec2, clear_m: f32, teleports: u32) -> Self {
        let mut run = Self::new(0, 0, 0);
        run.kind = RunKind::Home;
        run.phase = RunPhase::Home;
        run.waypoints = waypoints;
        run.camp = camp;
        run.clear_m = clear_m;
        run.teleports_at_start = teleports;
        run
    }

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

    fn tame_plan(&mut self, sim: &mut HorseSim, player: Vec3, bag: &Inventory) -> Plan {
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

    fn follow_plan(&mut self, sim: &HorseSim, player: Vec3) -> Plan {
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

    fn home_plan(&mut self, sim: &HorseSim, player: Vec3) -> Plan {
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

    /// Ends the run (`None` = pass). The run keeps its last state for the report.
    fn finish(&mut self, reason: Option<String>) {
        log::info!("horse run ({:?}) ends at {:.1} s: {}", self.kind, self.elapsed, reason.as_deref().unwrap_or("pass"));
        self.phase = RunPhase::Done;
        self.fail = Some(reason.unwrap_or_default());
    }

    /// Ends the run as a failure (the player was downed or died during it).
    pub fn abort(&mut self, why: &str) {
        if self.phase != RunPhase::Done {
            self.finish(Some(why.to_string()));
        }
    }

    /// The pass rules for a finished run, checked in order (the first failure is the reason).
    pub fn verdict(&self) -> Result<(), String> {
        if let Some(reason) = self.fail.as_deref().filter(|r| !r.is_empty()) {
            return Err(reason.to_string());
        }
        if self.kind == RunKind::Home {
            return match self.home_secs {
                Some(_) if self.teleports == 0 => Ok(()),
                Some(_) => Err(format!("the horse teleported {} times", self.teleports)),
                None => Err("the home walk never ended inside the zone".to_string()),
            };
        }
        let secs = self.tame_secs.ok_or_else(|| "the horse was never tamed".to_string())?;
        if !(PASS_MIN_S..=PASS_MAX_S).contains(&secs) {
            return Err(format!("tamed after {secs:.1} s, need {PASS_MIN_S:.0}-{PASS_MAX_S:.0} s"));
        }
        let used = self.food_start.saturating_sub(self.food_left);
        if used != FOOD_NEEDED {
            return Err(format!("{used} food used, need exactly {FOOD_NEEDED}"));
        }
        if !self.twin_gone {
            return Err("its wild twin is still in the herd".to_string());
        }
        if self.follow_m < FOLLOW_NEED_M {
            return Err(format!("the horse followed only {:.1} m, need {FOLLOW_NEED_M:.0} m", self.follow_m));
        }
        Ok(())
    }

    /// The report lines for stdout (the PASS / FAIL line is the last one).
    pub fn report(&self) -> Vec<String> {
        let verdict_line = |kind: &str, verdict: Result<(), String>| match verdict {
            Ok(()) => format!("horse {kind}: PASS"),
            Err(reason) => format!("horse {kind}: FAIL: {reason}"),
        };
        if self.kind == RunKind::Home {
            let secs = self.home_secs.map_or("none".to_string(), |s| format!("{s:.1}"));
            let stat = format!("horse home: seconds={secs} distance={:.1} teleports={}", self.home_gap, self.teleports);
            return vec![stat, verdict_line("home", self.verdict())];
        }
        let used = self.food_start.saturating_sub(self.food_left);
        let secs = self.tame_secs.map_or("none".to_string(), |s| format!("{s:.1}"));
        let stat = format!(
            "horse tame: seconds={secs} food={used} trust={:.0} feeds={} twin_gone={} follow_m={:.1} max_approach_speed={:.2}",
            self.trust, self.feeds, self.twin_gone, self.follow_m, self.max_speed
        );
        vec![stat, verdict_line("tame", self.verdict())]
    }
}

/// Godot yaw that faces `dir` (flat): forward = (-sin yaw, 0, -cos yaw).
pub fn yaw_facing(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

/// The food items in the bag (the scripted run counts what it used from this).
pub fn food_count(bag: &Inventory, food: &[String]) -> u32 {
    food.iter().map(|id| bag.count(id)).sum()
}

/// Distance outside the camp's square clear zone (0 inside it).
fn box_dist(p: Vec3, camp: Vec2) -> f32 {
    (p.x - camp.x).abs().max((p.z - camp.y).abs())
}

/// Where the home run starts and where it walks: 40 m outside the clear zone, on the line through
/// the camp's real gate, with the gate and the centre as the waypoints.
pub struct HomeRoute {
    pub start: Vec3,
    pub yaw: f32,
    pub waypoints: Vec<Vec2>,
    pub camp: Vec2,
    pub clear_m: f32,
}

/// Computes the home route from the first settlement (the real gate of the camp's walls).
pub fn home_route(wgen: &world::WorldGenerator, ground: &dyn Fn(f32, f32) -> f32) -> Option<HomeRoute> {
    let site = wgen.settlements().first()?;
    let wall_radius = CampLayoutConfigData::load_default().wall_radius;
    let clear_m = wgen.config().clear_radius;
    let center = Vec2::new(site.center.x, site.center.z);
    let gate = site.center + site.local(0.0, 0.0, -wall_radius);
    let dir = Vec2::new(gate.x - site.center.x, gate.z - site.center.z).normalize_or(Vec2::NEG_Y);
    // Scaled so the start is HOME_START_OUTSIDE_M beyond the clear zone's square, along the gate's line
    let reach = (clear_m + HOME_START_OUTSIDE_M) / dir.x.abs().max(dir.y.abs()).max(1e-4);
    let start2 = center + dir * reach;
    let start = Vec3::new(start2.x, ground(start2.x, start2.y), start2.y);
    Some(HomeRoute {
        start,
        yaw: yaw_facing(-dir),
        waypoints: vec![Vec2::new(gate.x, gate.z), center],
        camp: center,
        clear_m,
    })
}

/// Starts the home run: a tamed horse three metres to the player's side, and the run.
pub fn start_home(sim: &mut HorseSim, route: &HomeRoute, ground: &dyn Fn(f32, f32) -> f32) {
    let forward = Vec2::new(-route.yaw.sin(), -route.yaw.cos());
    let right = Vec2::new(-forward.y, forward.x);
    let at = Vec2::new(route.start.x, route.start.z) + right * SIDE_M;
    sim.tamed = Some(TamedHorse {
        id: TEST_TAMED_ID,
        wild_uid: None,
        coat: HorseCoat::Bay,
        name: "Bay horse".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(at.x, ground(at.x, at.y), at.y),
        yaw: route.yaw,
        clip: "idle".to_string(),
        speed: 0.0,
    });
    sim.tamed_draw_clip = "idle".to_string();
    sim.tame.run = Some(TameRun::home(route.waypoints.clone(), route.camp, route.clear_m, sim.tame_teleports));
}

/// Places the player for a tame test pose and sets up what it needs. `None` when no real horse is
/// near yet (the caller waits and tries again). Follow and stay need no herd: they spawn a tamed
/// horse three metres to the player's right. Returns the player's position and yaw.
pub fn place_pose(
    pose: TestPose,
    sim: &mut HorseSim,
    player: Vec3,
    player_yaw: f32,
    bag: &mut Inventory,
    ground: &dyn Fn(f32, f32) -> f32,
) -> Option<(Vec3, f32)> {
    match pose {
        TestPose::Follow | TestPose::Stay => {
            let mode = if pose == TestPose::Follow { HorseMode::Follow } else { HorseMode::Stay };
            let forward = Vec2::new(-player_yaw.sin(), -player_yaw.cos());
            let right = Vec2::new(-forward.y, forward.x);
            let at = Vec2::new(player.x, player.z) + right * SIDE_M;
            let pos = Vec3::new(at.x, ground(at.x, at.y), at.y);
            sim.tamed = Some(TamedHorse {
                id: TEST_TAMED_ID,
                wild_uid: None,
                coat: HorseCoat::Bay,
                name: "Bay horse".to_string(),
                mode,
                position: pos,
                yaw: yaw_facing(-forward),
                clip: "idle".to_string(),
                speed: 0.0,
            });
            sim.tamed_draw_clip = "idle".to_string();
            Some((player, player_yaw))
        }
        TestPose::Scare => {
            // The player stands where the flag put it, 25 m from the herd; the herd must exist first (R51-07)
            nearest_wild(sim, player, f32::MAX)?;
            Some((player, player_yaw))
        }
        TestPose::Approach | TestPose::Feed | TestPose::Tame => {
            let (id, _) = nearest_wild(sim, player, f32::MAX)?;
            let horse = sim.live_wild(id)?.position;
            let back = Vec2::new(player.x - horse.x, player.z - horse.z).normalize_or(Vec2::X);
            let dist = if pose == TestPose::Feed { STAND_M } else { POSE_DIST_M };
            let at = Vec2::new(horse.x, horse.z) + back * dist;
            match pose {
                TestPose::Feed => {
                    bag.add("apple", 3);
                }
                TestPose::Tame => {
                    bag.add("apple", START_APPLES);
                }
                _ => {}
            }
            let pos = Vec3::new(at.x, ground(at.x, at.y), at.y);
            Some((pos, yaw_facing(-back)))
        }
    }
}

/// The scripted driver: called once per frame before the game update. It turns the run's plan into
/// real input: holds the walk and crouch keys, presses E, and turns the view with the mouse.
pub fn script_input(input: &mut Input, dt: f32, ui: &UiState, actors: &mut ActorsState, play: &PlaySide) {
    if crate::horse_ride::drive::script_input(input, ui, actors) {
        return;
    }
    if super::scare_drive::script_input(input, dt, ui, actors) {
        return;
    }
    let Some(view) = actors.horses.as_mut() else { return };
    let Some(mut run) = view.sim.tame.run.take() else { return };
    if run.phase == RunPhase::Done {
        input.script_release_all();
        view.sim.tame.run = Some(run);
        return;
    }
    let (Some(p), Some(ps)) = (actors.player_ctrl.as_ref(), play.play.as_ref()) else {
        view.sim.tame.run = Some(run);
        return;
    };
    if actors.downed.is_down() || actors.combat.as_ref().is_some_and(|c| c.is_dead()) {
        run.abort("the player was downed or died during the run");
    }
    let yaw = p.yaw;
    let phase_before = run.phase;
    let plan = run.update(&mut view.sim, actors.player, &ps.inventory, dt);
    if run.phase != phase_before {
        log::info!("horse run: {:?} -> {:?} at {:.1} s", phase_before, run.phase, run.elapsed);
    }
    let keys = &ui.keys;
    input.script_hold(keys.movement.move_forward, plan.forward);
    input.script_hold(keys.movement.crouch, plan.crouch);
    if plan.press {
        input.script_press(keys.interact);
    }
    if let Some(target) = plan.aim {
        aim_input(input, target, yaw);
    }
    if run.phase == RunPhase::Done {
        input.script_release_all();
    }
    view.sim.tame.run = Some(run);
}

/// Turns the view towards `target` (Godot yaw) with the mouse, as a real player would.
pub fn aim_input(input: &mut Input, target: f32, yaw: f32) {
    let err = wrap_angle(target - yaw);
    // The camera turns by -dx * MOUSE_SENSITIVITY: this is the mouse movement that turns by `err`
    input.mouse_delta.0 += (-err * TURN_GAIN / MOUSE_SENSITIVITY).clamp(-TURN_MAX_PX, TURN_MAX_PX);
}

fn wrap_angle(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}
