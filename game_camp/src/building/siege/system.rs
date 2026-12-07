//! The per-tick siege simulation: attacker selection, hit cadence, and base damage.

use std::collections::HashMap;

use glam::Vec3;

use super::super::breach::{count_pushers, BreachConfig};
use super::super::def::BuildConfig;
use super::super::state::BaseState;
use super::config::SiegeConfig;

mod helpers;

/// Snapshot of a single zombie that may attack the player's base during a tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SiegeAttacker<'a> {
    pub id: u32,
    pub kind: &'a str,
    pub position: Vec3,
    pub chasing: bool,
}

/// Event emitted during a base-siege simulation tick.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SiegeEvent {
    Hit {
        attacker: u32,
        part_id: u32,
        amount: f32,
    },
    Broken {
        part_id: u32,
        position: Vec3,
    },
    Collapsed {
        part_id: u32,
    },
}

/// Result of one [`SiegeSystem::tick`] call.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SiegeFrame {
    pub events: Vec<SiegeEvent>,
    pub geometry_changed: bool,
    /// Part ids of the breakable parts (`breaching.json`) that broke this tick, for the toast.
    pub broken_parts: Vec<String>,
}

/// Tracks per-zombie hit cadence and the player's base-under-attack alert timer.
#[derive(Debug, Clone)]
pub struct SiegeSystem {
    cfg: SiegeConfig,
    /// Per-attacker `(elapsed_seconds, last_seen_tick_stamp)`.
    timers: HashMap<u32, (f32, u64)>,
    /// Reusable scratch list of `(attacker_index, dist_sq_to_player)` to avoid per-tick allocations.
    candidates: Vec<(usize, f32)>,
    alert_remaining: f32,
    tick_stamp: u64,
    /// R84 group pushing settings; the default (zero) turns crowd damage and kind multipliers off.
    breach: BreachConfig,
    /// Part each candidate pushes on this tick (parallel to `candidates`).
    targets: Vec<Option<u32>>,
    /// Number of attackers pushing on each part this tick.
    pushers: HashMap<u32, u32>,
}

impl SiegeSystem {
    /// Creates a new siege simulation system with the given configuration.
    pub fn new(cfg: SiegeConfig) -> Self {
        Self {
            cfg,
            timers: HashMap::new(),
            candidates: Vec::new(),
            alert_remaining: 0.0,
            tick_stamp: 0,
            breach: BreachConfig::default(),
            targets: Vec::new(),
            pushers: HashMap::new(),
        }
    }

    /// Turns on R84 group pushing and kind multipliers (from `data/breaching.json`).
    pub fn with_breach(mut self, breach: BreachConfig) -> Self {
        self.breach = breach;
        self
    }

    /// Advances base-siege timers, applies hits to blocking parts, and returns frame events.
    pub fn tick(
        &mut self,
        base: &mut BaseState,
        build: &BuildConfig,
        attackers: &[SiegeAttacker<'_>],
        player: Vec3,
        dt: f32,
    ) -> SiegeFrame {
        let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
        self.alert_remaining = (self.alert_remaining - dt).max(0.0);

        if base.is_empty() {
            self.timers.clear();
            return SiegeFrame::default();
        }

        let mut frame = SiegeFrame::default();
        if self.cfg.max_attackers == 0 || self.cfg.active_range < 0.0 || attackers.is_empty() {
            self.timers.clear();
            return frame;
        }

        helpers::gather_candidates(&mut self.candidates, &self.cfg, attackers, player);

        if self.candidates.is_empty() {
            self.timers.clear();
            return frame;
        }

        self.tick_stamp = self.tick_stamp.wrapping_add(1);
        let stamp = self.tick_stamp;
        let interval = self.cfg.hit_interval;

        let SiegeSystem {
            cfg,
            timers,
            candidates,
            alert_remaining,
            breach,
            targets,
            pushers,
            ..
        } = self;

        // R84: the part each candidate pushes on, and how many pile onto the same part
        helpers::fill_targets(targets, base, build, cfg, attackers, candidates, player);
        count_pushers(targets.as_slice(), pushers);

        for (k, &(idx, _)) in candidates.iter().enumerate() {
            if base.is_empty() {
                break;
            }
            let attacker = &attackers[idx];

            let Some(target_id) = targets[k] else {
                continue;
            };

            if !helpers::cadence_due(timers, attacker.id, stamp, dt, interval) {
                continue;
            }

            helpers::apply_hit(
                base,
                build,
                cfg,
                breach,
                pushers,
                target_id,
                attacker,
                &mut frame,
                alert_remaining,
            );
        }

        timers.retain(|_, (_, last_stamp)| *last_stamp == stamp);
        frame
    }

    /// Alert fade factor: `1.0` immediately after a hit, fading linearly to `0.0`.
    pub fn alert_fraction(&self) -> f32 {
        if self.cfg.alert_seconds <= 0.0 || self.alert_remaining <= 0.0 {
            0.0
        } else {
            (self.alert_remaining / self.cfg.alert_seconds).clamp(0.0, 1.0)
        }
    }

    /// Resets all per-attacker timers and clears the alert (call on player death or save load).
    pub fn clear(&mut self) {
        self.timers.clear();
        self.candidates.clear();
        self.alert_remaining = 0.0;
    }
}
