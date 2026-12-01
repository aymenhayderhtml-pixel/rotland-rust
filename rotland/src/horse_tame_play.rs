//! Taming wild horses and the tamed horse (R51-06b). This file holds the taming session and the
//! frame steps around the herd step; the pure rules are in `game::horses`.
//!
//! Frame order: `pre_step` (trust, shots, scares, holds, promotion) -> herd step -> `post_step`
//! (herd-level scares, eating shows `graze`) -> `follow::step_tamed` (the tamed horse moves).

pub mod follow;
pub mod prompt;
pub mod run;
pub mod scare_drive;
pub mod scare_run;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};

use game::horse_herds::WildHorseState;
use game::horses::{HorseCoat, TameOutcome, WildTameState, apply_shot_scare, scare, tame_tick, try_feed};
use game::items::Inventory;
use glam::{Vec2, Vec3};

use crate::horse_view::{HorseFrame, HorseSim, PlayerHorseState};

/// Horse-test poses the flags set up once the herds exist (`--horse=approach|feed|follow|stay|tame`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TestPose {
    Approach,
    Feed,
    Follow,
    Stay,
    Tame,
    /// `--horse=scare`: a scripted sprint at a real herd (R51-07).
    Scare,
}

/// Taming progress and the scripted run (R51-06b). Lives inside `HorseSim` (`sim.tame`).
#[derive(Default)]
pub struct TameSession {
    /// Taming progress per live wild horse id. Removed when the horse dies, despawns or is tamed.
    pub states: HashMap<u64, WildTameState>,
    /// The nearest wild horse within `approachRangeM` (it alone is held).
    pub approached: Option<u64>,
    /// Wild horse ids whose trust was cut this frame (a second scare must not cost trust again).
    pub scared_now: HashSet<u64>,
    /// New scares this frame: (herd, where the scare came from). The herd step starts the flight
    /// from its own threat source; `post_step` starts it here only when the herd step did not.
    pub scare_src: Vec<(u64, Vec3)>,
    /// The `--horse=tame` run, once started.
    pub run: Option<run::TameRun>,
    /// The `--horse=scare` run, once started (R51-07).
    pub scare: Option<scare_run::ScareRun>,
    /// A test pose waiting for the herds to exist.
    pub pending_pose: Option<TestPose>,
    /// Seconds the pending pose has waited.
    pub pending_wait: f32,
}

/// Planar distance (the horses and the player share the ground).
/// The wild horses as the scare run sees them this frame (R51-07). `blocked` marks water/buildings.
pub fn scare_seen(sim: &HorseSim, blocked: &dyn Fn(f32, f32) -> bool) -> Vec<scare_run::Seen> {
    sim.herds
        .horses()
        .map(|h| scare_run::Seen {
            id: h.id,
            pos: h.position,
            fleeing: h.state == WildHorseState::Flee,
            rearing: h.state == WildHorseState::Rear,
            dead: h.is_dead(),
            blocked: blocked(h.position.x, h.position.z),
        })
        .collect()
}

pub fn flat_dist(a: Vec3, b: Vec3) -> f32 {
    Vec2::new(a.x - b.x, a.z - b.z).length()
}

/// The nearest live wild horse within `range` of `player`: its id and distance.
pub fn nearest_wild(sim: &HorseSim, player: Vec3, range: f32) -> Option<(u64, f32)> {
    sim.herds
        .horses()
        .filter(|h| !h.is_dead())
        .map(|h| (h.id, flat_dist(h.position, player)))
        .filter(|(_, d)| *d <= range)
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Name of a tamed horse until R52 adds names: its coat, e.g. "Bay horse".
pub fn horse_name(coat_idx: u8) -> String {
    let coats = HorseCoat::all();
    format!("{} horse", coats[coat_idx as usize % coats.len()].label())
}

/// Runs the taming rules before the herd step. Returns the wild id of a horse tamed this frame,
/// so the view can carry its drawn pose over.
pub fn pre_step(sim: &mut HorseSim, f: &HorseFrame) -> Option<u64> {
    taming_pre(sim, f.player, f.pc, f.dt)
}

/// The taming rules before the herd step, with plain inputs (the tests use this).
pub fn taming_pre(sim: &mut HorseSim, player: Vec3, pc: PlayerHorseState, dt: f32) -> Option<u64> {
    let cfg = &sim.config;
    let running = pc.sprint && pc.speed > cfg.sprint_threshold_mps;
    // (id, wild uid, herd uid, position) of every live horse
    let live: Vec<(u64, u64, u64, Vec3)> = sim
        .herds
        .horses()
        .filter(|h| !h.is_dead())
        .map(|h| (h.id, h.wild_uid, h.herd_uid, h.position))
        .collect();
    let tamed_exists = sim.tamed.is_some();
    let tame = &mut sim.tame;
    tame.scared_now.clear();
    tame.scare_src.clear();
    if tamed_exists {
        tame.states.clear();
    }
    tame.states.retain(|id, _| live.iter().any(|l| l.0 == *id));

    // The nearest horse within approach range is the one approached. A tamed horse ends that.
    let nearest = live
        .iter()
        .filter(|l| flat_dist(l.3, player) <= cfg.approach_range_m)
        .min_by(|a, b| flat_dist(a.3, player).total_cmp(&flat_dist(b.3, player)));
    tame.approached = if tamed_exists { None } else { nearest.map(|l| l.0) };
    if let Some(id) = tame.approached
        && !running
    {
        tame.states.entry(id).or_default();
    }
    // Only the approached horse is held (it stands while the calm player is near or it eats).
    for l in &live {
        if Some(l.0) != tame.approached {
            sim.herds.set_calm_hold(l.0, false);
        }
    }
    if let Some(id) = tame.approached {
        let spooked = tame.states.get(&id).is_some_and(|s| s.spooked);
        sim.herds.set_calm_hold(id, !running && !spooked);
    }

    // Herds that are running now: a spooked horse in one of them stays spooked until it stops
    let fleeing: HashSet<u64> = sim
        .herds
        .horses()
        .filter(|h| !h.is_dead() && matches!(h.state, WildHorseState::Flee | WildHorseState::Rear))
        .map(|h| h.herd_uid)
        .collect();
    let hits = std::mem::take(&mut sim.hits);
    let shots = sim.shots.clone();
    let noises = sim.noises.clone();
    let loud_at = |pos: Vec3| noises.iter().find(|&&(p, r)| r >= cfg.loud_noise_min_radius_m && flat_dist(pos, p) <= r).map(|n| n.0);

    let tame = &mut sim.tame;
    let mut ids: Vec<u64> = tame.states.keys().copied().collect();
    ids.sort_unstable();
    let mut tamed_ready: Vec<u64> = Vec::new();
    for id in ids {
        let Some(&(_, _, herd, pos)) = live.iter().find(|l| l.0 == id) else {
            continue;
        };
        let dist = flat_dist(pos, player);
        let Some(state) = tame.states.get_mut(&id) else {
            continue;
        };
        let was_spooked = state.spooked;
        // A gunshot that hits, or that is heard close by, is a shot scare: applied BEFORE the tick
        // so the same shot's noise (in `noises`) only refreshes the timer and costs no trust again.
        // A hit's flight was already started by `hit_wild` from the shooter's side.
        let heard_shot = shots
            .iter()
            .find(|&&(p, r)| r >= cfg.loud_noise_min_radius_m && flat_dist(pos, p) <= r)
            .map(|n| n.0);
        if hits.contains(&id) || heard_shot.is_some() {
            apply_shot_scare(state, dist, cfg);
            tame.scared_now.insert(id);
            if let Some(src) = heard_shot {
                tame.scare_src.push((herd, src));
            }
        }
        match tame_tick(state, pos, player, pc.crouch, running, pc.speed, &noises, dt, cfg) {
            TameOutcome::Spooked { .. } => {
                // The source: the loud noise that reached this horse, else the player's running
                let src = loud_at(pos).unwrap_or(player);
                tame.scare_src.push((herd, src));
                tame.scared_now.insert(id);
            }
            TameOutcome::Tamed => tamed_ready.push(id),
            _ => {}
        }
        // A spooked horse stays spooked while its herd still runs (the spook ends with its timer)
        if was_spooked && !state.spooked && fleeing.contains(&herd) {
            state.spooked = true;
        }
    }

    let id = tamed_ready.first().copied()?;
    if tamed_exists {
        return None;
    }
    let name = sim.live_wild(id).map(|h| horse_name(h.coat_idx)).unwrap_or_else(|| "Wild horse".to_string());
    if !sim.promote_wild(id, name) {
        return None;
    }
    sim.tame.states.clear();
    sim.tame.approached = None;
    Some(id)
}

/// Runs after the herd step: a herd scared this frame scares its horses that have a taming state
/// (unless the taming rules already cut their trust this frame), a new scare the herd step did not
/// handle starts its flight from the real source, and an eating horse shows `graze`.
pub fn post_step(sim: &mut HorseSim, player: Vec3) {
    let cfg = &sim.config;
    let scared = sim.last_scared.clone();
    let horses: Vec<(u64, u64, Vec3)> = sim.herds.horses().map(|h| (h.id, h.herd_uid, h.position)).collect();
    let tame = &mut sim.tame;
    for (id, herd, pos) in horses {
        if !scared.contains(&herd) || tame.scared_now.contains(&id) {
            continue;
        }
        if let Some(state) = tame.states.get_mut(&id) {
            scare(state, cfg.scare_trust_loss, flat_dist(pos, player), cfg);
        }
    }
    // Only the herd step's own threat check starts flights from noises and running, so a herd
    // that it already scared is not called twice.
    let sources = std::mem::take(&mut sim.tame.scare_src);
    let mut started: HashSet<u64> = HashSet::new();
    for (herd, src) in sources {
        if !scared.contains(&herd) && started.insert(herd) {
            sim.herds.spook_herd(herd, src);
        }
    }
    sim.clip_override.clear();
    for (id, state) in &sim.tame.states {
        if state.eat_timer > 0.0 {
            sim.clip_override.insert(*id, "graze");
        }
    }
}

/// What a press of E does to a wild horse in feed range: `None` when no horse is in range,
/// `Some(Ok(food))` when it ate, `Some(Err(reason))` when it could not eat yet.
pub fn feed_nearest(sim: &mut HorseSim, player: Vec3, bag: &mut Inventory) -> Option<Result<String, &'static str>> {
    let (id, dist) = nearest_wild(sim, player, sim.config.feed_range_m)?;
    let cfg = &sim.config;
    let state = sim.tame.states.entry(id).or_default();
    Some(try_feed(state, dist, bag, cfg))
}
