//! The per-tick siege simulation: attacker selection, hit cadence, and base damage.

use std::collections::HashMap;

use glam::Vec3;

use super::super::breach::{count_pushers, hit_amount, BreachConfig};
use super::super::def::BuildConfig;
use super::super::state::BaseState;
use super::config::SiegeConfig;
use super::targeting::find_target_part;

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

        let active_range_sq = self.cfg.active_range * self.cfg.active_range;
        self.candidates.clear();
        for (idx, attacker) in attackers.iter().enumerate() {
            if !attacker.chasing {
                continue;
            }
            let dist_sq = attacker.position.distance_squared(player);
            if dist_sq <= active_range_sq {
                self.candidates.push((idx, dist_sq));
            }
        }

        if self.candidates.is_empty() {
            self.timers.clear();
            return frame;
        }

        let cmp = |a: &(usize, f32), b: &(usize, f32)| {
            a.1.total_cmp(&b.1)
                .then_with(|| attackers[a.0].id.cmp(&attackers[b.0].id))
        };
        let max = self.cfg.max_attackers;
        if self.candidates.len() > max {
            self.candidates.select_nth_unstable_by(max - 1, cmp);
            self.candidates.truncate(max);
        }
        self.candidates.sort_unstable_by(cmp);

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
        targets.clear();
        for &(idx, _) in candidates.iter() {
            targets.push(find_target_part(base, build, attackers[idx].position, player, cfg.reach));
        }
        count_pushers(targets.as_slice(), pushers);

        for (k, &(idx, _)) in candidates.iter().enumerate() {
            if base.is_empty() {
                break;
            }
            let attacker = &attackers[idx];

            let Some(target_id) = targets[k] else {
                continue;
            };

            let mut should_hit = false;
            if let Some((elapsed, last_stamp)) = timers.get_mut(&attacker.id) {
                if *last_stamp == stamp {
                    continue;
                }
                *last_stamp = stamp;
                *elapsed += dt;
                if interval <= 0.0 {
                    *elapsed = 0.0;
                    should_hit = true;
                } else if *elapsed >= interval {
                    *elapsed = (*elapsed - interval).clamp(0.0, interval);
                    should_hit = true;
                }
            } else {
                let mut elapsed = dt;
                if interval <= 0.0 {
                    elapsed = 0.0;
                    should_hit = true;
                } else if elapsed >= interval {
                    elapsed = (elapsed - interval).clamp(0.0, interval);
                    should_hit = true;
                }
                timers.insert(attacker.id, (elapsed, stamp));
            }

            if !should_hit {
                continue;
            }

            let is_door = base
                .get(target_id)
                .and_then(|p| build.get(&p.part))
                .is_some_and(|d| d.is_door);
            let base_damage = cfg.damage_for(attacker.kind);
            let door_mult = if is_door { cfg.door_multiplier.max(0.0) } else { 1.0 };
            // R84: breakable parts (door, window, barricade) take the crowd bonus; walls do not
            let breakable = base.get(target_id).and_then(|p| breach.kind_mult(&p.part));
            let pushing = pushers.get(&target_id).copied().unwrap_or(1);
            let amount = match breakable {
                Some(kind_mult) => hit_amount(base_damage * door_mult, kind_mult, pushing, breach),
                None => base_damage * door_mult,
            };
            if amount <= 0.0 {
                continue;
            }

            let Some(part) = base.get_mut(target_id) else {
                continue;
            };
            let part_pos = part.position;
            let broken = part.hp <= amount;
            if !broken {
                part.hp -= amount;
            }

            frame.events.push(SiegeEvent::Hit {
                attacker: attacker.id,
                part_id: target_id,
                amount,
            });
            *alert_remaining = cfg.alert_seconds.max(0.0);

            if broken {
                if let Some(p) = base.get(target_id) {
                    frame.broken_parts.push(p.part.clone());
                }
                base.parts.retain(|p| p.id != target_id);
                frame.events.push(SiegeEvent::Broken {
                    part_id: target_id,
                    position: part_pos,
                });
                frame.geometry_changed = true;

                for collapsed_id in base.collapse_unsupported() {
                    frame.events.push(SiegeEvent::Collapsed {
                        part_id: collapsed_id,
                    });
                }
            }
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
