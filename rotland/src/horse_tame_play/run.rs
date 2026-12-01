//! Test poses and the scripted `--horse=tame` run (R51-06b). The run walks the player crouched at
//! the real crouch speed and presses E through the same horse path a player's E uses (no direct
//! feeding), then walks away to check the tamed horse follows.

use game::horses::{HorseCoat, HorseMode, TamedHorse};
use game::items::Inventory;
use glam::{Vec2, Vec3};

use super::{TestPose, flat_dist, nearest_wild};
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
/// How long the run may take before it gives up.
// new: DECISIONS 2026-12-01 (run time limit, a little over the 120 s pass limit)
pub const RUN_LIMIT_S: f32 = 180.0;
/// The crouch and walk speeds the player has (game_player/src/player.rs CROUCH_SPEED, WALK_SPEED).
// data: player.rs CROUCH_SPEED 2.0
pub const CROUCH_WALK_MPS: f32 = 2.0;
// data: player.rs WALK_SPEED 4.0
pub const UPRIGHT_WALK_MPS: f32 = 4.0;
/// How far the crouched player stands from the horse to feed it (inside the 2.5 m feed range).
// new: DECISIONS 2026-12-01 (feed standing distance, 0.5 m inside feedRangeM)
pub const STAND_M: f32 = 2.0;
/// The distance the test poses stand from a real horse.
pub const POSE_DIST_M: f32 = 10.0;
/// How far to the side of the player the `--horse=follow|stay` tamed horse stands.
// new: DECISIONS 2026-12-01 (test tamed horse side offset)
const SIDE_M: f32 = 3.0;
/// The id of the test tamed horse (`--horse=follow|stay`), far from every real id.
// new: DECISIONS 2026-12-01 (test tamed horse id, kept far from the wild ids)
const TEST_TAMED_ID: u64 = 1 << 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RunPhase {
    /// Walking up crouched from about 10 m.
    Approach,
    /// Standing crouched near the horse: E feeds it when it can eat.
    Feed,
    /// Tamed: the player walks away and the horse must follow.
    Follow,
    Done,
}

/// The state of one scripted run.
#[derive(Clone, Debug)]
pub struct TameRun {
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
    /// `Some(reason)` when the run failed; `Some("")` when it passed.
    pub fail: Option<String>,
    pub reported: bool,
}

/// What the run needs from the frame.
pub struct RunInput<'a> {
    pub dt: f32,
    pub player: &'a mut Vec3,
    pub yaw: &'a mut f32,
    pub crouch: &'a mut bool,
    pub bag: &'a mut Inventory,
    pub ground: &'a dyn Fn(f32, f32) -> f32,
}

/// Where a test pose puts the player (and the yaw to face the horse).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placement {
    pub pos: Vec3,
    pub yaw: f32,
}

/// Godot yaw that faces `dir` (flat): forward = (-sin yaw, 0, -cos yaw).
pub fn yaw_facing(dir: Vec2) -> f32 {
    (-dir.x).atan2(-dir.y)
}

/// The food items in the bag (the scripted run counts what it used from this).
pub fn food_count(bag: &Inventory, food: &[String]) -> u32 {
    food.iter().map(|id| bag.count(id)).sum()
}

impl TameRun {
    pub fn new(wild_id: u64, wild_uid: u64, food_start: u32) -> Self {
        Self {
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
            fail: None,
            reported: false,
        }
    }

    /// The part of a frame before the E decision: walks the player and says whether E is pressed.
    /// `true` only in the feed phase, when the horse can eat now.
    pub fn before_press(&mut self, sim: &HorseSim, inp: &mut RunInput) -> bool {
        if self.phase == RunPhase::Done {
            return false;
        }
        self.elapsed += inp.dt;
        self.food_left = food_count(inp.bag, &sim.config.food_items);
        if let Some(state) = sim.tame.states.get(&self.wild_id) {
            self.trust = state.trust;
            self.feeds = state.feeds;
        }
        if sim.tamed.is_some() && self.phase != RunPhase::Follow {
            self.phase = RunPhase::Follow;
            self.tame_secs = Some(self.elapsed);
            self.twin_gone = !sim.wild_uid_alive(self.wild_uid);
        }
        if self.phase == RunPhase::Follow {
            return self.follow_step(sim, inp);
        }
        if self.elapsed > RUN_LIMIT_S {
            return self.finish(Some(format!("not tamed in {RUN_LIMIT_S:.0} s (trust {:.0}, feeds {})", self.trust, self.feeds)));
        }
        let Some(horse) = sim.live_wild(self.wild_id).map(|h| h.position) else {
            return self.finish(Some("the wild horse went away before it was tamed".to_string()));
        };
        *inp.crouch = true;
        let dist = flat_dist(horse, *inp.player);
        if dist > STAND_M {
            walk(inp, horse, CROUCH_WALK_MPS);
            if self.phase == RunPhase::Feed && dist > STAND_M + 1.0 {
                self.phase = RunPhase::Approach;
            }
            return false;
        }
        self.phase = RunPhase::Feed;
        face(inp, horse);
        let state = sim.tame.states.get(&self.wild_id);
        let can_eat = state.is_some_and(|s| !s.spooked && s.eat_timer <= 0.0 && s.feed_cooldown <= 0.0);
        can_eat && self.feeds < FOOD_NEEDED && self.food_left > 0
    }

    /// Phase Follow: the player walks away; the horse's path is what counts.
    fn follow_step(&mut self, sim: &HorseSim, inp: &mut RunInput) -> bool {
        let Some(horse) = sim.tamed.as_ref().map(|t| t.position) else {
            return self.finish(Some("the tamed horse is gone".to_string()));
        };
        if let Some(prev) = self.last_horse {
            self.follow_m += flat_dist(prev, horse);
        }
        self.last_horse = Some(horse);
        if self.walk_dir == Vec2::ZERO {
            let away = Vec2::new(inp.player.x - horse.x, inp.player.z - horse.z);
            self.walk_dir = away.normalize_or(Vec2::X);
        }
        *inp.crouch = false;
        let step = self.walk_dir * UPRIGHT_WALK_MPS * inp.dt;
        inp.player.x += step.x;
        inp.player.z += step.y;
        inp.player.y = (inp.ground)(inp.player.x, inp.player.z);
        *inp.yaw = yaw_facing(self.walk_dir);
        if self.follow_m >= FOLLOW_NEED_M {
            return self.finish(None);
        }
        let limit = self.tame_secs.unwrap_or(self.elapsed) + 90.0;
        if self.elapsed > limit {
            return self.finish(Some(format!("the horse followed only {:.1} m, need {FOLLOW_NEED_M:.0} m", self.follow_m)));
        }
        false
    }

    /// Ends the run with the verdict (`None` = pass). Returns false: no press after the end.
    fn finish(&mut self, reason: Option<String>) -> bool {
        self.phase = RunPhase::Done;
        self.fail = Some(reason.unwrap_or_default());
        false
    }

    /// The pass rules for a finished run, checked in order (the first failure is the reason).
    pub fn verdict(&self) -> Result<(), String> {
        if let Some(reason) = self.fail.as_deref().filter(|r| !r.is_empty()) {
            return Err(reason.to_string());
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
        let used = self.food_start.saturating_sub(self.food_left);
        let secs = self.tame_secs.map_or("none".to_string(), |s| format!("{s:.1}"));
        let verdict = match self.verdict() {
            Ok(()) => "horse tame: PASS".to_string(),
            Err(reason) => format!("horse tame: FAIL: {reason}"),
        };
        vec![
            format!(
                "horse tame: seconds={secs} food={used} trust={:.0} feeds={} twin_gone={} follow_m={:.1}",
                self.trust, self.feeds, self.twin_gone, self.follow_m
            ),
            verdict,
        ]
    }
}

/// Moves the player flat towards `target` at `speed` (the ground follows).
fn walk(inp: &mut RunInput, target: Vec3, speed: f32) {
    let to = Vec2::new(target.x - inp.player.x, target.z - inp.player.z);
    let dist = to.length();
    let step = (speed * inp.dt).min(dist);
    if dist > 1e-4 {
        let d = to / dist * step;
        inp.player.x += d.x;
        inp.player.z += d.y;
    }
    inp.player.y = (inp.ground)(inp.player.x, inp.player.z);
    face(inp, target);
}

fn face(inp: &mut RunInput, target: Vec3) {
    let to = Vec2::new(target.x - inp.player.x, target.z - inp.player.z);
    if to.length_squared() > 1e-6 {
        *inp.yaw = yaw_facing(to.normalize());
    }
}

/// Places the player for a test pose and sets up what it needs. `None` when no real horse is near
/// yet (the caller waits and tries again). Follow and stay need no herd: they spawn a tamed horse
/// three metres to the player's right.
pub fn place_pose(
    pose: TestPose,
    sim: &mut HorseSim,
    player: Vec3,
    player_yaw: f32,
    bag: &mut Inventory,
    ground: &dyn Fn(f32, f32) -> f32,
) -> Option<Placement> {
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
            Some(Placement { pos: player, yaw: player_yaw })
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
            Some(Placement { pos, yaw: yaw_facing(-back) })
        }
    }
}
