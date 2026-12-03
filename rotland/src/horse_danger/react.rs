//! What a hurt or dead horse does (R53-07): the flee run, the thrown rider, the death and the body.

use game::horses::danger::HorseEvent;
use game::horse_herds::turn_towards;
use glam::{Vec2, Vec3};

use crate::horse_ride::RidePhase;
use crate::horse_tame_play::follow::move_tamed;
use crate::horse_view::{HorseFrame, HorseSim};

/// Zombies within this distance (m) set the direction of the flee.
// new: DECISIONS 2026-12-03 (R53-07 zombie scan radius for the flee direction, from the brief)
const FLEE_SCAN_M: f32 = 60.0;

/// The most health events kept in the list (R53-09 drains it).
// new: DECISIONS 2026-12-03 (R53-07 event list cap, from the brief)
const MAX_EVENTS: usize = 32;

/// Advances the horse's health by `dt`: the flee and body timers, the get-up timer, the throw flag and
/// the death. `zombies_xz` are the live zombies' flat positions (x, z).
pub fn run(sim: &mut HorseSim, dt: f32, zombies_xz: &[[f32; 2]]) {
    sim.getup_s = (sim.getup_s - dt).max(0.0);
    sim.zombie_clear = zombie_clear(sim, zombies_xz);
    let zombie_within = !sim.zombie_clear;
    let events = sim.danger.tick(dt, zombie_within, &sim.danger_cfg);
    if events.contains(&HorseEvent::BodyGone) {
        sim.tamed = None;
        sim.care.saddled = false;
    }
    push_events(sim, events);
    while let Some(i) = sim.danger_events.iter().position(|e| *e == HorseEvent::Thrown) {
        sim.danger_events.remove(i);
        sim.throw_pending = true;
    }
    sim.apply_danger_clip();
}

/// Appends events to the list, dropping the oldest beyond `MAX_EVENTS`.
pub fn push_events(sim: &mut HorseSim, events: Vec<HorseEvent>) {
    sim.danger_events.extend(events);
    let extra = sim.danger_events.len().saturating_sub(MAX_EVENTS);
    sim.danger_events.drain(..extra);
}

/// True when no zombie is within `flee_clear_m` of the horse (or there is no horse).
fn zombie_clear(sim: &HorseSim, zombies_xz: &[[f32; 2]]) -> bool {
    let Some(t) = sim.tamed.as_ref() else { return true };
    let horse = Vec2::new(t.position.x, t.position.z);
    let clear_m = sim.danger_cfg.flee_clear_m;
    !zombies_xz.iter().any(|z| Vec2::from(*z).distance(horse) <= clear_m)
}

/// The point `dist_m` away from the horse, in the direction away from the centre of the zombies
/// within `FLEE_SCAN_M`. None when no zombie is that near, or the horse stands on their centre
/// (the horse then keeps its last heading).
pub fn flee_target(horse_xz: [f32; 2], zombies_xz: &[[f32; 2]], dist_m: f32) -> Option<[f32; 2]> {
    let horse = Vec2::from(horse_xz);
    let near: Vec<Vec2> = zombies_xz
        .iter()
        .map(|z| Vec2::from(*z))
        .filter(|z| z.distance(horse) <= FLEE_SCAN_M)
        .collect();
    if near.is_empty() {
        return None;
    }
    let centre = near.iter().copied().sum::<Vec2>() / near.len() as f32;
    let away = (horse - centre).normalize_or_zero();
    if away == Vec2::ZERO {
        return None;
    }
    Some((horse + away * dist_m).to_array())
}

/// Moves a fleeing horse at gallop speed, turning towards its flee point (`flee_target`). With no
/// zombie near it keeps its heading. A dead horse stands still. Does nothing for a calm horse.
pub fn flee_move(sim: &mut HorseSim, f: &HorseFrame, zombies_xz: &[[f32; 2]]) {
    if sim.danger.is_dead() {
        if let Some(t) = sim.tamed.as_mut() {
            t.speed = 0.0;
        }
        return;
    }
    if !sim.danger.is_fleeing() {
        return;
    }
    let Some(t) = sim.tamed.as_ref() else { return };
    let (old_pos, old_yaw) = (t.position, t.yaw);
    let horse = [old_pos.x, old_pos.z];
    // data: horse.json gallopSpeedMps (the flee point is one second of gallop away)
    let gallop = sim.config.gallop_speed_mps;
    let heading = Vec2::new(-old_yaw.sin(), -old_yaw.cos());
    let dir = flee_target(horse, zombies_xz, gallop)
        .map(|p| (Vec2::from(p) - Vec2::from(horse)).normalize_or_zero())
        .filter(|d| *d != Vec2::ZERO)
        .unwrap_or(heading);
    // The game's yaw: forward is (-sin yaw, -cos yaw)
    let wanted_yaw = (-dir.x).atan2(-dir.y);
    let turn_rate = sim.herds.config.turn_rate_deg_per_sec.to_radians() * f.dt;
    let new_yaw = turn_towards(old_yaw, wanted_yaw, turn_rate);
    if let Some(t) = sim.tamed.as_mut() {
        t.yaw = new_yaw;
        t.clip = "gallop".to_string();
    }
    sim.tamed_draw_clip = "gallop".to_string();
    let wish = Vec3::new(dir.x, 0.0, dir.y) * gallop;
    move_tamed(sim, f, old_pos, wish);
}

/// The horse threw its rider (R53-07): the riding phase ends at once (no speed check) and the rider
/// lands `rider_side_offset_m` to the horse's left, on the ground. Returns that spot, or None when
/// there is no horse. The caller moves the rider and clears the riding state.
pub fn throw_off(sim: &mut HorseSim, ground: &dyn Fn(f32, f32) -> f32) -> Option<Vec3> {
    let t = sim.tamed.as_ref()?;
    // The horse's left, in the game's yaw convention (right is (cos yaw, -sin yaw))
    let left = Vec2::new(-t.yaw.cos(), t.yaw.sin());
    let side = Vec2::new(t.position.x, t.position.z) + left * sim.ride_cfg.rider_side_offset_m;
    let lift = sim.ride_cfg.dismount_lift_m;
    sim.ride_phase = RidePhase::Off;
    Some(Vec3::new(side.x, ground(side.x, side.y) + lift, side.y))
}

#[cfg(test)]
#[path = "react_tests.rs"]
mod tests;
