//! Player squads on missions (v3 W3): send, travel, attack/defend/scout, then walk home.
//! All randomness goes through `RegionState::rng`, so a seed always gives the same outcome.

use serde::{Deserialize, Serialize};

use super::config::RegionConfig;
use super::rng::next_f32;
use super::state::{RegionEvent, RegionState, Territory};

/// Where a squad is on its trip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SquadPhase {
    /// Walking from `from` to `to`.
    #[default]
    Travel,
    /// Defending `to` until `days_left` runs out.
    Stationed,
    /// Walking back home to `from`.
    Return,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Squad {
    pub from: String,
    pub to: String,
    pub size: u32,
    /// "attack", "defend" or "scout".
    pub mission: String,
    /// Days until it arrives / finishes defending / comes home.
    pub days_left: u32,
    /// v3 W3: trip phase; missing in older saves = Travel.
    #[serde(default)]
    pub phase: SquadPhase,
    /// v3 W3: result word ("won", "lost", "defended", "scouted") once the mission resolves.
    #[serde(default)]
    pub outcome: String,
}

fn nonneg(v: f32) -> f32 {
    if v.is_finite() {
        v.max(0.0)
    } else {
        0.0
    }
}

/// Shortest number of neighbour steps from `from` to `to` (None if not connected).
fn steps_between(cfg: &RegionConfig, from: &str, to: &str) -> Option<u32> {
    if from == to {
        return Some(0);
    }
    let mut visited: Vec<&str> = vec![from];
    let mut frontier: Vec<&str> = vec![from];
    let mut steps = 0u32;
    while !frontier.is_empty() {
        steps += 1;
        let mut next = Vec::new();
        for &cur in &frontier {
            for pair in &cfg.neighbours {
                let other = if pair[0] == cur {
                    pair[1].as_str()
                } else if pair[1] == cur {
                    pair[0].as_str()
                } else {
                    continue;
                };
                if other == to {
                    return Some(steps);
                }
                if cfg.territory(other).is_some() && !visited.contains(&other) {
                    visited.push(other);
                    next.push(other);
                }
            }
        }
        frontier = next;
    }
    None
}

fn travel_days(cfg: &RegionConfig, from: &str, to: &str) -> u32 {
    let steps = steps_between(cfg, from, to).unwrap_or(1).max(1);
    steps
        .saturating_mul(cfg.squads.travel_days_per_step.max(1))
        .max(1)
}

/// Validates and queues a squad order from a player holding; people leave the holding at once.
pub fn send_squad(
    s: &mut RegionState,
    cfg: &RegionConfig,
    from: &str,
    to: &str,
    size: u32,
    mission: &str,
) -> Result<(), String> {
    if !matches!(mission, "attack" | "defend" | "scout") {
        return Err("unknown mission".into());
    }
    if from == to {
        return Err("same place".into());
    }
    if size == 0 {
        return Err("no squad".into());
    }
    let from_t = s.get(from).ok_or_else(|| "unknown place".to_string())?;
    if s.get(to).is_none() || cfg.territory(to).is_none() {
        return Err("unknown place".into());
    }
    if from_t.owner != "player" {
        return Err("not your holding".into());
    }
    // The holding always keeps at least 1 person at home.
    let max_send = from_t.population.saturating_sub(1);
    if size > max_send {
        return Err(if max_send == 0 {
            "No one can go: keep 1 at home".into()
        } else {
            format!("Only {max_send} people can go")
        });
    }
    let steps = steps_between(cfg, from, to).ok_or_else(|| "too far".to_string())?;
    if steps == 0 || steps > cfg.squads.max_target_steps.max(1) {
        return Err("too far".into());
    }
    let target = s.get(to).ok_or_else(|| "unknown place".to_string())?;
    match mission {
        "attack" if target.owner == "player" => return Err("not an enemy".into()),
        "defend" if target.owner != "player" => return Err("not your holding".into()),
        _ => {}
    }
    let days = steps
        .saturating_mul(cfg.squads.travel_days_per_step.max(1))
        .max(1);
    let from_mut = s
        .territories
        .iter_mut()
        .find(|t| t.id == from)
        .ok_or_else(|| "unknown place".to_string())?;
    from_mut.population = from_mut.population.saturating_sub(size);
    s.squads.push(Squad {
        from: from.to_string(),
        to: to.to_string(),
        size,
        mission: mission.to_string(),
        days_left: days,
        phase: SquadPhase::Travel,
        outcome: String::new(),
    });
    Ok(())
}

/// True while a scout has revealed `territory` for today or later.
pub fn is_scouted(s: &RegionState, territory: &str) -> bool {
    s.scouted_until.get(territory).is_some_and(|&day| day >= s.day)
}

fn flip_to_player(t: &mut Territory) {
    t.owner = "player".to_string();
    t.leader = None;
    t.focus = "balanced".to_string();
    t.horde = 0.0;
    t.threat = 0.0;
}

/// One attack battle against the target's horde or owner defence.
fn resolve_attack(
    s: &mut RegionState,
    cfg: &RegionConfig,
    sq: &Squad,
    events: &mut Vec<RegionEvent>,
) -> (String, u32) {
    let Some(idx) = s.territories.iter().position(|t| t.id == sq.to) else {
        return ("lost".to_string(), sq.size);
    };
    let roll = 1.0 + (next_f32(&mut s.rng) * 2.0 - 1.0) * cfg.squads.roll_spread;
    let squad_strength = nonneg(sq.size as f32 * cfg.squads.attack_power_per_unit * roll);
    let owner = s.territories[idx].owner.clone();
    let horde = nonneg(s.territories[idx].horde);
    let defence = nonneg(s.territories[idx].defence);
    let fought_horde = owner == "zombies" || horde > 0.0;
    let enemy = if fought_horde { horde } else { defence };
    let won = squad_strength >= enemy;
    let ratio = enemy / squad_strength.max(0.0001);
    let loss_frac = if won {
        (ratio * cfg.squads.win_loss_factor).clamp(0.0, 1.0)
    } else {
        let extra = (ratio - 1.0).max(0.0) * cfg.squads.lose_extra_loss_per_ratio;
        (cfg.squads.lose_base_loss + extra).clamp(0.0, 1.0)
    };
    let losses = ((sq.size as f32 * loss_frac).round() as u32).min(sq.size);
    let survivors = sq.size.saturating_sub(losses);
    if won {
        let at_war = s.relations.get(&owner).is_some_and(|r| r == "war");
        let can_flip = owner == "zombies" || owner == "none" || at_war;
        let cut = sq.size as f32 * nonneg(cfg.squads.horde_cut_per_unit);
        let t = &mut s.territories[idx];
        let old_owner = t.owner.clone();
        let mut flipped = false;
        if fought_horde {
            t.horde = nonneg(t.horde - cut);
            if t.horde <= 0.0 {
                t.horde = 0.0;
                if can_flip {
                    flip_to_player(t);
                    flipped = true;
                }
            }
        } else if can_flip {
            flip_to_player(t);
            flipped = true;
        }
        if flipped {
            let territory = t.id.clone();
            events.push(RegionEvent::OwnerChanged {
                territory,
                from: old_owner,
                to: "player".to_string(),
            });
        }
    }
    // A captured empty holding (pop 0) would stay empty forever: the survivors stay there as its people.
    if won && s.territories[idx].owner == "player" && s.territories[idx].population == 0 {
        s.territories[idx].population = survivors.max(1);
        return ("won".to_string(), 0);
    }
    (if won { "won" } else { "lost" }.to_string(), survivors)
}

/// Daily squad step: walk, resolve missions (attack/defend/scout), defend for N days, come home.
pub fn step_day(s: &mut RegionState, cfg: &RegionConfig, events: &mut Vec<RegionEvent>) {
    let mut out = Vec::with_capacity(s.squads.len());
    for mut sq in std::mem::take(&mut s.squads) {
        match sq.phase {
            SquadPhase::Travel => {
                if sq.days_left > 1 {
                    sq.days_left -= 1;
                    out.push(sq);
                    continue;
                }
                sq.days_left = 0;
                let back = travel_days(cfg, &sq.from, &sq.to).max(1);
                match sq.mission.as_str() {
                    "scout" => {
                        if s.get(&sq.to).is_some() {
                            let until = s.day + cfg.squads.scout_reveal_days;
                            s.scouted_until.insert(sq.to.clone(), until);
                        }
                        sq.outcome = "scouted".to_string();
                        sq.phase = SquadPhase::Return;
                        sq.days_left = back;
                    }
                    "defend" => {
                        let ready = s
                            .territories
                            .iter()
                            .find(|t| t.id == sq.to)
                            .is_some_and(|t| t.owner == "player");
                        if ready {
                            let bonus = sq.size as f32 * nonneg(cfg.squads.defend_power_per_unit);
                            if let Some(t) = s.territories.iter_mut().find(|t| t.id == sq.to) {
                                t.defence = nonneg(t.defence + bonus);
                            }
                            sq.outcome = "defended".to_string();
                            sq.phase = SquadPhase::Stationed;
                            sq.days_left = cfg.squads.defend_days;
                            if sq.days_left == 0 {
                                sq.phase = SquadPhase::Return;
                                sq.days_left = back;
                            }
                        } else {
                            sq.outcome = "lost".to_string();
                            sq.phase = SquadPhase::Return;
                            sq.days_left = back;
                        }
                    }
                    "attack" => {
                        let (outcome, survivors) = resolve_attack(s, cfg, &sq, events);
                        sq.size = survivors;
                        sq.outcome = outcome;
                        sq.phase = SquadPhase::Return;
                        sq.days_left = back;
                    }
                    _ => {
                        sq.outcome = "lost".to_string();
                        sq.phase = SquadPhase::Return;
                        sq.days_left = back;
                    }
                }
                out.push(sq);
            }
            SquadPhase::Stationed => {
                if sq.days_left > 1 {
                    sq.days_left -= 1;
                    out.push(sq);
                } else {
                    sq.days_left = travel_days(cfg, &sq.from, &sq.to).max(1);
                    sq.phase = SquadPhase::Return;
                    out.push(sq);
                }
            }
            SquadPhase::Return => {
                if sq.days_left > 1 {
                    sq.days_left -= 1;
                    out.push(sq);
                } else {
                    if let Some(t) = s.territories.iter_mut().find(|t| t.id == sq.from) {
                        t.population = t.population.saturating_add(sq.size);
                    }
                    events.push(RegionEvent::SquadReturned {
                        to: sq.to.clone(),
                        survivors: sq.size,
                        outcome: sq.outcome.clone(),
                    });
                }
            }
        }
    }
    s.squads = out;
}

#[cfg(test)]
#[path = "squads_tests.rs"]
mod squads_tests;
