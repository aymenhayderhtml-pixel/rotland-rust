//! Helpers for the siege tick: candidate selection, hit cadence, and damage application.

use std::collections::HashMap;

use glam::Vec3;

use super::super::super::breach::{hit_amount, BreachConfig};
use super::super::super::def::BuildConfig;
use super::super::super::state::BaseState;
use super::super::config::SiegeConfig;
use super::super::targeting::find_target_part;
use super::{SiegeAttacker, SiegeFrame};

/// Gathers in-range chasing attackers and keeps the closest `max_attackers`.
pub(super) fn gather_candidates(
    candidates: &mut Vec<(usize, f32)>,
    cfg: &SiegeConfig,
    attackers: &[SiegeAttacker<'_>],
    player: Vec3,
) {
    let active_range_sq = cfg.active_range * cfg.active_range;
    candidates.clear();
    for (idx, attacker) in attackers.iter().enumerate() {
        if !attacker.chasing {
            continue;
        }
        let dist_sq = attacker.position.distance_squared(player);
        if dist_sq <= active_range_sq {
            candidates.push((idx, dist_sq));
        }
    }

    if candidates.is_empty() {
        return;
    }

    let cmp = |a: &(usize, f32), b: &(usize, f32)| {
        a.1.total_cmp(&b.1)
            .then_with(|| attackers[a.0].id.cmp(&attackers[b.0].id))
    };
    let max = cfg.max_attackers;
    if candidates.len() > max {
        candidates.select_nth_unstable_by(max - 1, cmp);
        candidates.truncate(max);
    }
    candidates.sort_unstable_by(cmp);
}

/// Fills the per-candidate target part ids for this tick.
pub(super) fn fill_targets(
    targets: &mut Vec<Option<u32>>,
    base: &BaseState,
    build: &BuildConfig,
    cfg: &SiegeConfig,
    attackers: &[SiegeAttacker<'_>],
    candidates: &[(usize, f32)],
    player: Vec3,
) {
    targets.clear();
    for &(idx, _) in candidates.iter() {
        targets.push(find_target_part(base, build, attackers[idx].position, player, cfg.reach));
    }
}

/// Advances one attacker's hit timer and reports whether it may hit this tick.
pub(super) fn cadence_due(
    timers: &mut HashMap<u32, (f32, u64)>,
    attacker_id: u32,
    stamp: u64,
    dt: f32,
    interval: f32,
) -> bool {
    if let Some((elapsed, last_stamp)) = timers.get_mut(&attacker_id) {
        if *last_stamp == stamp {
            return false;
        }
        *last_stamp = stamp;
        *elapsed += dt;
        if interval <= 0.0 {
            *elapsed = 0.0;
            true
        } else if *elapsed >= interval {
            *elapsed = (*elapsed - interval).clamp(0.0, interval);
            true
        } else {
            false
        }
    } else {
        let mut elapsed = dt;
        let hit = if interval <= 0.0 {
            elapsed = 0.0;
            true
        } else if elapsed >= interval {
            elapsed = (elapsed - interval).clamp(0.0, interval);
            true
        } else {
            false
        };
        timers.insert(attacker_id, (elapsed, stamp));
        hit
    }
}

/// Applies one attacker hit (with R84 crowd/kind modifiers) to a target part.
#[allow(clippy::too_many_arguments)]
pub(super) fn apply_hit(
    base: &mut BaseState,
    build: &BuildConfig,
    cfg: &SiegeConfig,
    breach: &BreachConfig,
    pushers: &HashMap<u32, u32>,
    target_id: u32,
    attacker: &SiegeAttacker<'_>,
    frame: &mut SiegeFrame,
    alert_remaining: &mut f32,
) {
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
        return;
    }

    let Some(part) = base.get_mut(target_id) else {
        return;
    };
    let part_pos = part.position;
    let broken = part.hp <= amount;
    if !broken {
        part.hp -= amount;
    }

    frame.events.push(super::SiegeEvent::Hit {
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
        frame.events.push(super::SiegeEvent::Broken {
            part_id: target_id,
            position: part_pos,
        });
        frame.geometry_changed = true;

        for collapsed_id in base.collapse_unsupported() {
            frame.events.push(super::SiegeEvent::Collapsed {
                part_id: collapsed_id,
            });
        }
    }
}
