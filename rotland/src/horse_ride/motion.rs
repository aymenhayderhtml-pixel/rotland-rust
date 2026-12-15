//! The ridden horse per frame (R52-07a): the mount and dismount timers, the gait and stamina, the
//! slope and water rules, the turn, the walk through the physics mover (trees, fences and cars stop
//! it), and the rider seated on the horse. While ridden, the tamed-horse follow does not run.

use game::{Player, Riding};
use game::horses::care::is_hungry;
use game::horses::ride::{Gait, RideConfig, slope_factor, speed_for, step_gait, water_factor};
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::WorldGenerator;

use super::controls::RideControls;
use super::mount::RidePhase;
use crate::horse_tame_play::follow::{horse_mover, slide_xz};
use crate::horse_view::HorseSim;

/// Shortest move sub-step (m): a 0.15 m gallop frame is split so a thin fence is never skipped.
// new: DECISIONS 2026-12-02 (ridden horse sub-step, the same as the wild herds' subStepM)
const SUB_STEP_M: f32 = 0.25;
/// How far above the height map the mover's feet sit (m). The physics ground is a few cm higher than the
/// height function on the slopes, and a capsule that starts inside it is pushed back (R52-07c).
// new: DECISIONS 2026-12-03 (R52-07c ridden horse feet skin for the mover)
const FEET_SKIN_M: f32 = 0.05;
/// How far ahead the slope under the horse is read (m).
// new: DECISIONS 2026-12-02 (slope look-ahead for the ridden horse)
const SLOPE_LOOK_M: f32 = 1.0;
/// Below this speed (m/s) the horse counts as standing still and shows its idle clip.
// new: DECISIONS 2026-12-02 (standing-still speed, the same as the tamed horse's)
const STILL_MPS: f32 = 0.25;

/// The world the ridden horse moves in.
pub struct RideWorld<'a> {
    pub wgen: &'a WorldGenerator,
    pub physics: &'a PhysicsWorld,
    pub ground: &'a dyn Fn(f32, f32) -> f32,
}

/// What the ride step did this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RideEvent {
    None,
    /// The rider finished climbing on this frame.
    Mounted,
    /// The rider finished getting off on this frame.
    GotOff,
}

/// One frame of riding. Runs the mount or dismount timer, or moves the ridden horse and seats the
/// rider. Does nothing when the player is not on this horse.
pub fn frame_ride(
    dt: f32,
    controls: RideControls,
    w: &RideWorld,
    sim: &mut HorseSim,
    riding: &mut Riding,
    player: &mut Player,
) -> RideEvent {
    let Some(id) = sim.tamed.as_ref().map(|t| t.id.to_string()) else {
        if riding.horse_id().is_some() {
            *riding = Riding::None;
        }
        sim.ride_phase = RidePhase::Off;
        return RideEvent::None;
    };
    match sim.ride_phase {
        RidePhase::Mounting(s) => {
            hold_still(dt, sim);
            // A mount picture (R52-07b, R52-10) holds the rider in the middle of the mount
            let s = if sim.ride_picture.is_some_and(|p| p.mid_mount) { s } else { s + dt };
            if s < sim.ride_cfg.mount_seconds {
                sim.ride_phase = RidePhase::Mounting(s);
                return RideEvent::None;
            }
            sim.ride_phase = RidePhase::Off;
            *riding = Riding::Horse(id.clone());
            seat(player, sim);
            return RideEvent::Mounted;
        }
        RidePhase::Dismounting(s) => {
            hold_still(dt, sim);
            let s = s + dt;
            if s < sim.ride_cfg.dismount_seconds {
                sim.ride_phase = RidePhase::Dismounting(s);
                seat(player, sim);
                return RideEvent::None;
            }
            sim.ride_phase = RidePhase::Off;
            *riding = Riding::None;
            land(player, sim, w.ground);
            return RideEvent::GotOff;
        }
        RidePhase::Off => {}
    }
    if riding.horse_id() != Some(id.as_str()) {
        return RideEvent::None;
    }
    ride_step(dt, controls, w, sim);
    seat(player, sim);
    RideEvent::None
}

/// The horse stands still while the rider climbs on or off (stamina still regains).
fn hold_still(dt: f32, sim: &mut HorseSim) {
    let cfg = sim.ride_cfg.clone();
    step_gait(&mut sim.ride, Gait::Idle, dt, &cfg);
    if let Some(t) = sim.tamed.as_mut() {
        t.speed = 0.0;
        t.clip = "idle".to_string();
    }
    sim.tamed_draw_clip = "idle".to_string();
}

/// Moves the ridden horse one frame: gait, turn, slope and water speed factors, then the walk.
fn ride_step(dt: f32, controls: RideControls, w: &RideWorld, sim: &mut HorseSim) {
    let cfg = sim.ride_cfg.clone();
    let mut wanted = controls.wanted_gait();
    let hungry = is_hungry(&sim.care, &sim.care_cfg);
    if !hungry {
        sim.hungry_toasted = false;
    }
    if wanted == Gait::Gallop && hungry {
        // A hungry horse trots instead; the ride shows the toast once (R52-10)
        wanted = Gait::Trot;
        sim.hungry_gallop_refused = true;
    }
    let gait = step_gait(&mut sim.ride, wanted, dt, &cfg);
    // V10 V7: the breed sets how fast the horse moves (draft slow, courser fast)
    let breed_mul = sim.tamed.as_ref().map_or(1.0, |t| super::breed::speed_mul(t.breed()));
    let Some(t) = sim.tamed.as_mut() else { return };
    // A turns left (yaw grows counter-clockwise), D turns right
    t.yaw -= controls.turn * cfg.turn_deg_per_sec.to_radians() * dt;
    let fwd = flat_forward(t.yaw);
    let start = t.position;
    let ground_here = (w.ground)(start.x, start.z);
    let ahead = (w.ground)(start.x + fwd.x * SLOPE_LOOK_M, start.z + fwd.z * SLOPE_LOOK_M);
    let uphill_deg = ((ahead - ground_here) / SLOPE_LOOK_M).atan().to_degrees();
    let depth = water_depth(w.wgen, start.x, start.z, ground_here);
    let speed = match (slope_factor(uphill_deg, &cfg), water_factor(depth, &cfg)) {
        (Some(slope), Some(water)) => speed_for(gait, &cfg) * slope * water * breed_mul,
        _ => 0.0,
    };
    let blocked = |p: Vec2| ridden_blocked(w, p, cfg.shallow_max_depth_m);
    let end = walk(w.physics, start, fwd * speed, dt, &blocked, w.ground);
    let measured = Vec2::new(end.x - start.x, end.z - start.z).length() / dt.max(1e-4);
    t.position = end;
    t.speed = measured;
    let clip = if measured < STILL_MPS { "idle" } else { gait.clip() };
    t.clip = clip.to_string();
    sim.tamed_draw_clip = clip.to_string();
}

/// Walks the horse by `velocity * dt` through the physics mover, in sub-steps of at most
/// `SUB_STEP_M`, sliding along any blocked edge. Solids stop it (trees, fences, cars); the feet
/// follow the ground after every sub-step, so the capsule never sinks into a slope it climbs
/// (R52-07c: the feet used to stay at the start height, so the mover pushed back on any hill).
/// Returns the new feet position.
pub fn walk(physics: &PhysicsWorld, start: Vec3, velocity: Vec3, dt: f32, blocked: &dyn Fn(Vec2) -> bool, ground: &dyn Fn(f32, f32) -> f32) -> Vec3 {
    let steps = ((velocity.length() * dt / SUB_STEP_M).ceil() as u32).max(1);
    let sub_dt = dt / steps as f32;
    let mover = horse_mover();
    let mut cur = start;
    for _ in 0..steps {
        // The mover's feet sit a few cm above the height map: its collision ground is a little higher
        let feet = Vec3::new(cur.x, ground(cur.x, cur.z) + FEET_SKIN_M, cur.z);
        let moved = mover.move_and_slide(physics, feet, velocity, sub_dt);
        let xz = slide_xz(Vec2::new(cur.x, cur.z), Vec2::new(moved.position.x, moved.position.z), blocked);
        cur = Vec3::new(xz.x, ground(xz.x, xz.y), xz.y);
    }
    cur
}

/// The rider's seat: the seat height above the horse's feet, facing the way the horse faces.
fn seat(player: &mut Player, sim: &HorseSim) {
    let Some(t) = sim.tamed.as_ref() else { return };
    player.position = t.position + Vec3::Y * sim.ride_cfg.seat_height_m;
    player.yaw = t.yaw;
    player.velocity = Vec3::ZERO;
}

/// The player lands on the horse's left, on the ground (`riderSideOffsetM`, `dismountLiftM`).
fn land(player: &mut Player, sim: &HorseSim, ground: &dyn Fn(f32, f32) -> f32) {
    let Some(t) = sim.tamed.as_ref() else { return };
    let cfg: &RideConfig = &sim.ride_cfg;
    let left = -flat_right(t.yaw);
    let xz = Vec2::new(t.position.x, t.position.z) + Vec2::new(left.x, left.z) * cfg.rider_side_offset_m;
    player.position = Vec3::new(xz.x, ground(xz.x, xz.y) + cfg.dismount_lift_m, xz.y);
    player.velocity = Vec3::ZERO;
}

/// Flat forward of a yaw, in the game's convention: `(-sin yaw, 0, -cos yaw)`.
pub fn flat_forward(yaw: f32) -> Vec3 {
    game::yaw_forward(yaw)
}

/// Flat right of a yaw: forward crossed with up, so a yaw of 0 faces -Z with +X on the right.
pub fn flat_right(yaw: f32) -> Vec3 {
    let f = flat_forward(yaw);
    Vec3::new(-f.z, 0.0, f.x)
}

/// Metres of water over the ground at `(x, z)` (0 on dry land). Lakes first, then rivers.
pub fn water_depth(wgen: &WorldGenerator, x: f32, z: f32, ground_y: f32) -> f32 {
    if let Some(lake) = wgen.lake() {
        let d = lake.depth_at(Vec2::new(x, z));
        if d > 0.0 {
            return d;
        }
    }
    wgen.rivers().water_at(x, z).map_or(0.0, |surface| (surface - ground_y).max(0.0))
}

/// Where the ridden horse may not step: indoors, the metro site, and water deeper than the horse
/// wades (`shallowMaxDepthM`; shallow water is allowed at a slower pace). Towns and the camp are not blocked for the
/// rider, so the owner can ride into a town street.
fn ridden_blocked(w: &RideWorld, p: Vec2, max_wade_m: f32) -> bool {
    terrain_blocked(w.wgen, p, (w.ground)(p.x, p.y), max_wade_m)
}

/// The terrain rule for the ridden horse at `p` (ground height `ground_y`), shared with the scripted
/// run's route planner (R52-11).
pub fn terrain_blocked(wgen: &WorldGenerator, p: Vec2, ground_y: f32, max_wade_m: f32) -> bool {
    wgen.indoors(p.x, p.y)
        || water_depth(wgen, p.x, p.y, ground_y) > max_wade_m
        || wgen.metro_world().is_some_and(|m| m.layout.near(p))
}
