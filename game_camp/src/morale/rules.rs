//! Pure morale rules (V10 N3): night change, work speed, guard skill, leaving, downed deaths.

use super::config::MoraleConfig;
use super::state::{CampMember, NightReport};

/// Job speed multiplier from morale: slow when low, a little faster when very high.
pub fn morale_work_factor(morale: f32, cfg: &MoraleConfig) -> f32 {
    if morale < cfg.low_below {
        cfg.low_work_mult
    } else if morale >= cfg.high_above {
        1.0 + cfg.high_work_bonus
    } else {
        1.0
    }
}

/// Job speed of a member: profession, traits and morale.
pub fn work_speed(m: &CampMember, cfg: &MoraleConfig) -> f32 {
    let mut mult = cfg.profession(&m.profession).work * morale_work_factor(m.morale, cfg);
    for t in m.traits.iter().filter_map(|id| cfg.trait_def(id)) {
        mult *= t.work_mult;
    }
    mult
}

/// Guard skill of a member: profession and traits (morale does not change it).
pub fn guard_skill(m: &CampMember, cfg: &MoraleConfig) -> f32 {
    let mut mult = cfg.profession(&m.profession).guard;
    for t in m.traits.iter().filter_map(|id| cfg.trait_def(id)) {
        mult *= t.guard_mult;
    }
    mult
}

/// Morale change of one member for one night (before clamping to 0..max).
pub fn nightly_delta(m: &CampMember, cfg: &MoraleConfig, r: &NightReport) -> f32 {
    let g = cfg.gain;
    let l = cfg.loss;
    let mut d = 0.0;
    if r.food_kinds >= cfg.food_kinds_needed {
        d += g.food_variety;
    }
    if r.hungry {
        d -= l.hunger;
    }
    if r.comfort {
        d += g.comfort;
    }
    if m.has_bed {
        d += g.bed;
    } else {
        d -= l.no_bed;
    }
    if r.won {
        d += g.night_won;
    }
    if r.raided {
        d -= l.raid;
    }
    d -= l.death * r.deaths as f32;
    for t in m.traits.iter().filter_map(|id| cfg.trait_def(id)) {
        d += t.morale_per_night;
    }
    d
}

/// True when a member under the leave line walks out (`roll` is 0..1).
pub fn leaves_camp(m: &CampMember, cfg: &MoraleConfig, roll: impl FnOnce() -> f32) -> bool {
    m.morale < cfg.leave_below && roll() < cfg.leave_chance
}

/// Chance (0..1) that a downed, unhelped member dies for good.
pub fn downed_death_chance(m: &CampMember, cfg: &MoraleConfig) -> f32 {
    let mut chance = cfg.downed_death_chance;
    for t in m.traits.iter().filter_map(|id| cfg.trait_def(id)) {
        chance += t.downed_death_bonus;
    }
    chance.clamp(0.0, 1.0)
}

/// Picks `traitsMin..=traitsMax` distinct trait ids. `roll` gives numbers in 0..1.
pub fn pick_traits(cfg: &MoraleConfig, mut roll: impl FnMut() -> f32) -> Vec<String> {
    let span = cfg.traits_max - cfg.traits_min;
    let count = cfg.traits_min + ((roll() * (span + 1) as f32) as usize).min(span);
    let mut picked: Vec<String> = Vec::new();
    let mut tries = 0;
    while picked.len() < count && tries < 100 {
        tries += 1;
        let idx = ((roll() * cfg.traits.len() as f32) as usize).min(cfg.traits.len() - 1);
        let id = &cfg.traits[idx].id;
        if !picked.contains(id) {
            picked.push(id.clone());
        }
    }
    picked
}

/// One text line for the camp panel: profession, traits and morale.
pub fn member_summary(m: &CampMember, cfg: &MoraleConfig) -> String {
    let names: Vec<&str> = m
        .traits
        .iter()
        .filter_map(|id| cfg.trait_def(id))
        .map(|t| t.name.as_str())
        .collect();
    let mood = if m.morale < cfg.low_below {
        "low"
    } else if m.morale >= cfg.high_above {
        "high"
    } else {
        "ok"
    };
    format!("{} | {} | morale {:.0} ({mood})", m.profession, names.join(", "), m.morale)
}
