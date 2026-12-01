//! `--horse=scare` (R51-07): the player sprints at a real herd with real keys, stops when the herd
//! runs, then waits. Every frame it records the horses and the verdict checks the rules in the brief.

use std::collections::HashMap;

use glam::{Vec2, Vec3};

/// Longest a sprint may last before the run stops it (the herd should run well before this).
// new: DECISIONS 2026-12-01 (scare run: longest sprint before the run gives up on a scare)
pub const SPRINT_MAX_S: f32 = 12.0;
/// Time after the player stops that the run still watches the herd.
// new: DECISIONS 2026-12-01 (scare run: watch time after the stop, past the 10 s rule)
pub const WATCH_AFTER_STOP_S: f32 = 12.0;
/// The run stops the sprint when the player is this close to the herd centre.
// new: DECISIONS 2026-12-01 (scare run: stop the sprint this close to the herd)
pub const STOP_NEAR_M: f32 = 6.0;
/// Pass rule: nobody still fleeing this long after the player stops.
// new: DECISIONS 2026-12-01 (brief rule: nobody still fleeing 10 s after the player stops)
pub const CALM_LIMIT_S: f32 = 10.0;
/// Pass rule: no horse goes further than this from its first spot.
pub const MAX_DIST_M: f32 = 100.0;
/// Pass rule: horses keep at least this far apart.
pub const MIN_SPACING_M: f32 = 2.4;
/// Pass rule: no horse moves faster than this in one frame (the brief: 9 m/s x dt x 1.1).
pub const MAX_SPEED_MPS: f32 = 9.0;
// new: DECISIONS 2026-12-01 (brief rule: one frame may move 9 m/s x dt x 1.1)
pub const STEP_SLACK: f32 = 1.1;

/// What the player does this frame in the scare run.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScarePlan {
    pub forward: bool,
    pub sprint: bool,
    pub aim: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScarePhase {
    /// Sprinting at the herd.
    Sprint,
    /// The player has stopped; the herd is watched.
    Watch,
    Done,
}

/// One horse as the run sees it this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub id: u64,
    pub pos: Vec3,
    pub fleeing: bool,
    pub rearing: bool,
    pub dead: bool,
    pub blocked: bool,
}

/// Per-horse memory across frames.
#[derive(Clone, Debug)]
struct Track {
    start: Vec3,
    last: Vec3,
    fled: bool,
    reared: bool,
    dead: bool,
}

/// Everything the verdict needs. Filled by `ScareRun::sample`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScareMetrics {
    pub horses: usize,
    pub reared: usize,
    pub fled: usize,
    pub living_unfled: usize,
    pub calm_after_stop_s: Option<f32>,
    pub fleeing_at_end: usize,
    pub longest_m: f32,
    pub max_step_m: f32,
    pub max_step_excess: f32,
    pub min_spacing_m: f32,
    pub blocked_hits: u32,
    pub stopped: bool,
    pub fail: Option<String>,
}

/// The pass rules of the brief, as a pure check. `Ok(())` only when every rule holds.
pub fn verdict(m: &ScareMetrics) -> Result<(), String> {
    if let Some(why) = &m.fail {
        return Err(why.clone());
    }
    if m.horses == 0 {
        return Err("no wild horses in the herd".into());
    }
    if !m.stopped {
        return Err("the herd never ran, so the player never stopped".into());
    }
    if m.living_unfled > 0 {
        return Err(format!("{} living horse(s) never fled", m.living_unfled));
    }
    if m.fleeing_at_end > 0 {
        return Err(format!("{} horse(s) still fleeing at the end", m.fleeing_at_end));
    }
    match m.calm_after_stop_s {
        Some(s) if s <= CALM_LIMIT_S => {}
        Some(s) => return Err(format!("still fleeing {s:.1} s after the player stopped (limit {CALM_LIMIT_S} s)")),
        None => return Err("no calm moment was recorded".into()),
    }
    if m.longest_m > MAX_DIST_M {
        return Err(format!("a horse went {:.1} m (limit {MAX_DIST_M} m)", m.longest_m));
    }
    if m.max_step_excess > 0.0 {
        return Err(format!("a horse moved {:.3} m in one frame, over the limit by {:.3} m", m.max_step_m, m.max_step_excess));
    }
    if m.horses >= 2 && m.min_spacing_m < MIN_SPACING_M {
        return Err(format!("two horses were {:.2} m apart (limit {MIN_SPACING_M} m)", m.min_spacing_m));
    }
    if m.blocked_hits > 0 {
        return Err(format!("{} horse-frame(s) inside water or a building", m.blocked_hits));
    }
    Ok(())
}

/// The state of one scare run.
#[derive(Clone, Debug)]
pub struct ScareRun {
    pub elapsed: f32,
    pub phase: ScarePhase,
    /// Horses seen at the start (within 60 m of the player).
    pub start_ids: Vec<u64>,
    pub herd_center: Vec2,
    stop_at: Option<f32>,
    last_flee_after_stop: Option<f32>,
    tracks: HashMap<u64, Track>,
    pub metrics: ScareMetrics,
    pub reported: bool,
}

impl ScareRun {
    pub fn new(start: &[Seen], player: Vec3) -> Self {
        let ids: Vec<u64> = start.iter().filter(|s| !s.dead).map(|s| s.id).collect();
        let center = if start.is_empty() {
            Vec2::new(player.x, player.z)
        } else {
            let sum: Vec2 = start.iter().map(|s| Vec2::new(s.pos.x, s.pos.z)).sum();
            sum / start.len() as f32
        };
        Self {
            elapsed: 0.0,
            phase: ScarePhase::Sprint,
            start_ids: ids,
            herd_center: center,
            stop_at: None,
            last_flee_after_stop: None,
            tracks: HashMap::new(),
            metrics: ScareMetrics { min_spacing_m: f32::INFINITY, ..ScareMetrics::default() },
            reported: false,
        }
    }

    /// The keys for this frame (called before the game update).
    pub fn plan(&mut self, player: Vec3, dt: f32, any_fleeing: bool) -> ScarePlan {
        self.elapsed += dt;
        let to_herd = Vec2::new(self.herd_center.x - player.x, self.herd_center.y - player.z);
        let aim = Some(crate::horse_tame_play::run::yaw_facing(to_herd.normalize_or(Vec2::Y)));
        if self.phase == ScarePhase::Sprint {
            let near = to_herd.length() <= STOP_NEAR_M;
            if any_fleeing || near || self.elapsed >= SPRINT_MAX_S {
                self.phase = ScarePhase::Watch;
                self.stop_at = Some(self.elapsed);
                self.metrics.stopped = true;
            }
        }
        match self.phase {
            ScarePhase::Sprint => ScarePlan { forward: true, sprint: true, aim },
            ScarePhase::Watch => {
                let stop = self.stop_at.unwrap_or(self.elapsed);
                if self.elapsed - stop >= WATCH_AFTER_STOP_S {
                    self.phase = ScarePhase::Done;
                }
                ScarePlan { forward: false, sprint: false, aim: None }
            }
            ScarePhase::Done => ScarePlan::default(),
        }
    }

    /// Records this frame's horses after the game update. `dt` is the frame time.
    pub fn sample(&mut self, seen: &[Seen], dt: f32) {
        let m = &mut self.metrics;
        let stop = self.stop_at;
        let mut living: Vec<(Vec3, u64)> = Vec::new();
        let mut any_fleeing = false;
        for s in seen {
            if !self.start_ids.contains(&s.id) {
                continue;
            }
            let t = self.tracks.entry(s.id).or_insert(Track { start: s.pos, last: s.pos, fled: false, reared: false, dead: false });
            if s.dead {
                t.dead = true;
                continue;
            }
            let step = t.last.distance(s.pos);
            let limit = MAX_SPEED_MPS * dt * STEP_SLACK;
            if step > m.max_step_m {
                m.max_step_m = step;
            }
            m.max_step_excess = m.max_step_excess.max(step - limit);
            t.last = s.pos;
            t.fled |= s.fleeing;
            t.reared |= s.rearing;
            m.longest_m = m.longest_m.max(t.start.distance(s.pos));
            if s.blocked {
                m.blocked_hits += 1;
            }
            any_fleeing |= s.fleeing;
            living.push((s.pos, s.id));
        }
        for i in 0..living.len() {
            for j in i + 1..living.len() {
                let d = Vec2::new(living[i].0.x - living[j].0.x, living[i].0.z - living[j].0.z).length();
                m.min_spacing_m = m.min_spacing_m.min(d);
            }
        }
        if any_fleeing && stop.is_some() {
            self.last_flee_after_stop = Some(self.elapsed);
        }
        m.horses = self.start_ids.len();
        m.reared = self.tracks.values().filter(|t| t.reared).count();
        m.fled = self.tracks.values().filter(|t| t.fled).count();
        // A horse never seen counts as not fled: it cannot be shown to have run.
        m.living_unfled = self
            .start_ids
            .iter()
            .filter(|id| self.tracks.get(id).is_none_or(|t| !t.dead && !t.fled))
            .count();
        m.fleeing_at_end = seen.iter().filter(|s| s.fleeing && !s.dead).count();
        if let Some(stop_t) = stop {
            m.calm_after_stop_s = Some(self.last_flee_after_stop.map_or(0.0, |t| (t - stop_t).max(0.0)));
        }
    }

    pub fn finish(&mut self, fail: Option<String>) {
        self.metrics.fail = fail;
        self.phase = ScarePhase::Done;
    }

    /// The result lines for the console, the last one `PASS` or `FAIL: <reason>`.
    pub fn report(&self) -> Vec<String> {
        let m = &self.metrics;
        let stats = format!(
            "horse scare: horses={} reared={} fled={} calm_after_stop_s={:.1} longest_m={:.1} max_step_m={:.3} min_spacing_m={:.2} blocked={}",
            m.horses,
            m.reared,
            m.fled,
            m.calm_after_stop_s.unwrap_or(-1.0),
            m.longest_m,
            m.max_step_m,
            if m.min_spacing_m.is_finite() { m.min_spacing_m } else { -1.0 },
            m.blocked_hits,
        );
        let verdict_line = match verdict(m) {
            Ok(()) => "horse scare: PASS".to_string(),
            Err(why) => format!("horse scare: FAIL: {why}"),
        };
        vec![stats, verdict_line]
    }
}

#[cfg(test)]
#[path = "scare_run_tests.rs"]
mod tests;
