//! Daily region rules: food, zombie hordes, migration, threat, overrun and faction takeover.
//! Allocation-light (no per-neighbour Vec), deterministic through `state.rng` only.

use super::config::RegionConfig;
use super::rng::next_f32;
use super::state::{RegionEvent, RegionState};

fn idx(cfg: &RegionConfig, id: &str) -> Option<usize> {
    cfg.territories.iter().position(|d| d.id == id)
}

fn for_each_neighbour<F: FnMut(usize)>(cfg: &RegionConfig, me: usize, mut f: F) {
    let id = cfg.territories[me].id.as_str();
    for pair in &cfg.neighbours {
        if pair[0] == id {
            if let Some(j) = idx(cfg, &pair[1]) {
                f(j);
            }
        } else if pair[1] == id && let Some(j) = idx(cfg, &pair[0]) {
            f(j);
        }
    }
}

fn nonneg(v: f32) -> f32 {
    if v.is_finite() {
        v.max(0.0)
    } else {
        0.0
    }
}

fn clamp01(v: f32) -> f32 {
    if v.is_finite() {
        v.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

pub fn tick_day(s: &mut RegionState, cfg: &RegionConfig) -> Vec<RegionEvent> {
    s.day += 1;
    let mut events = Vec::new();
    let n = s.territories.len();

    // 1. Food, horde growth and defence.
    for t in &mut s.territories {
        let pop = t.population as f32;
        let food_delta = pop * cfg.food_per_worker - pop * cfg.food_per_person;
        t.food = nonneg(t.food + food_delta);
        if t.owner == "zombies" {
            t.horde = nonneg(t.horde + cfg.horde_growth);
            t.population = 0;
            t.defence = 0.0;
        } else {
            let target = pop * cfg.defence_per_pop;
            let d = t.defence + (target - t.defence) * cfg.defence_growth;
            t.defence = nonneg(d);
        }
    }

    // 2. Big zombie hordes may move to their weakest neighbour.
    for i in 0..n {
        if s.territories[i].owner != "zombies" {
            continue;
        }
        let horde = s.territories[i].horde;
        if horde < cfg.horde_migrate_min {
            continue;
        }
        if next_f32(&mut s.rng) >= cfg.horde_migrate_chance {
            continue;
        }
        let mut best: Option<(usize, f32)> = None;
        for_each_neighbour(cfg, i, |j| {
            let t = &s.territories[j];
            if t.owner == "zombies" {
                return;
            }
            let score = t.defence + t.horde;
            if best.is_none_or(|(bj, bs)| score < bs || (score == bs && j < bj)) {
                best = Some((j, score));
            }
        });
        if let Some((j, _)) = best {
            let size = horde * cfg.horde_migrate_frac;
            if size > 0.0 {
                s.territories[i].horde = nonneg(s.territories[i].horde - size);
                s.territories[j].horde = nonneg(s.territories[j].horde + size);
                events.push(RegionEvent::HordeMoved {
                    from: s.territories[i].id.clone(),
                    to: s.territories[j].id.clone(),
                    size,
                });
            }
        }
    }

    // 3. Threat from hordes (own and next door), lowered by defence; threat 1 -> overrun.
    for i in 0..n {
        if s.territories[i].owner == "zombies" {
            s.territories[i].threat = 0.0;
            continue;
        }
        let own_horde = s.territories[i].horde;
        let mut neighbour_horde = 0.0f32;
        for_each_neighbour(cfg, i, |j| {
            neighbour_horde += s.territories[j].horde;
        });
        let defence = s.territories[i].defence;
        let delta =
            (own_horde + neighbour_horde) * cfg.threat_per_horde - defence * cfg.threat_from_defence;
        let t = &mut s.territories[i];
        t.threat = clamp01(t.threat + delta);
        if t.threat >= 1.0 {
            let pop = t.population as f32;
            t.owner = "zombies".to_string();
            t.horde = nonneg(t.horde + pop * cfg.overrun_horde_per_pop);
            t.population = 0;
            t.food = 0.0;
            t.defence = 0.0;
            t.threat = 0.0;
            events.push(RegionEvent::Overrun { territory: t.id.clone() });
        }
    }

    // 4. A faction with spare strength may take a weak "none"/zombie neighbour.
    for i in 0..n {
        let owner = s.territories[i].owner.clone();
        if owner == "zombies" || owner == "none" {
            continue;
        }
        if s.territories[i].food < cfg.takeover_spare_food
            || s.territories[i].defence < cfg.takeover_spare_defence
        {
            continue;
        }
        if next_f32(&mut s.rng) >= cfg.takeover_chance {
            continue;
        }
        let pop = s.territories[i].population;
        let mut best: Option<(usize, f32)> = None;
        for_each_neighbour(cfg, i, |j| {
            let t = &s.territories[j];
            let weak = (t.owner == "none" || t.owner == "zombies")
                && t.horde <= cfg.takeover_max_horde;
            if !weak {
                return;
            }
            let score = t.defence + t.horde;
            if best.is_none_or(|(bj, bs)| score < bs || (score == bs && j < bj)) {
                best = Some((j, score));
            }
        });
        if let Some((j, _)) = best {
            let from = s.territories[j].owner.clone();
            let new_pop = (pop / 4).max(3);
            let t = &mut s.territories[j];
            t.owner = owner.clone();
            t.population = new_pop;
            t.defence = 0.0;
            t.food = new_pop as f32;
            t.horde = 0.0;
            t.threat = 0.0;
            events.push(RegionEvent::OwnerChanged {
                territory: t.id.clone(),
                from,
                to: owner.clone(),
            });
        }
    }

    events
}
