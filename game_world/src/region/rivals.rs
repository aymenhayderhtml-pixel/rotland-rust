//! Rival factions (v3 W3): goals, raids, trade pacts, expansion, tribute demands and truces.
//! Deterministic through `state.rng` only; numbers come from data/region_rivals.json.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use serde::Deserialize;

use super::config::RegionConfig;
use super::rng::next_f32;
use super::state::{RegionEvent, RegionState};

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RivalFactionDef {
    #[serde(default = "d_goal")]
    pub goal: String,
    #[serde(default)]
    pub raid_chance: f32,
    #[serde(default = "d_raid_food_frac")]
    pub raid_food_frac: f32,
    #[serde(default)]
    pub trade_food_per_day: f32,
    #[serde(default)]
    pub attack_chance: f32,
    #[serde(default = "d_attack_per_pop")]
    pub attack_per_pop: f32,
    #[serde(default = "d_attack_defence_loss")]
    pub attack_defence_loss: f32,
    #[serde(default = "d_expand_max_horde")]
    pub expand_max_horde: f32,
    #[serde(default = "d_expand_min_pop")]
    pub expand_min_pop: u32,
    #[serde(default)]
    pub tribute_chance: f32,
    #[serde(default)]
    pub tribute_food: f32,
    #[serde(default = "d_tribute_days")]
    pub tribute_days: u32,
    #[serde(default = "d_truce_cost")]
    pub truce_cost_food: f32,
    #[serde(default)]
    pub allows_trade: bool,
    /// Spread goal (v3 W6): chance per day to raise horde in one neighbouring territory.
    #[serde(default)]
    pub spread_chance: f32,
    #[serde(default)]
    pub spread_horde: f32,
    /// Spread goal: threat removed from the faction's own territories each day.
    #[serde(default)]
    pub spread_threat_drop: f32,
}

fn d_goal() -> String { "hold".into() }
fn d_raid_food_frac() -> f32 { 0.30 }
fn d_attack_per_pop() -> f32 { 0.10 }
fn d_attack_defence_loss() -> f32 { 0.25 }
fn d_expand_max_horde() -> f32 { 4.0 }
fn d_expand_min_pop() -> u32 { 10 }
fn d_tribute_days() -> u32 { 3 }
fn d_truce_cost() -> f32 { 10.0 }

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RivalsConfig {
    #[serde(default = "d_truce_break_chance")]
    pub truce_break_chance: f32,
    /// W7-BALANCE: no tribute demands before this day (a quiet start for the home camp).
    #[serde(default)]
    pub tribute_from_day: i32,
    #[serde(default)]
    pub factions: BTreeMap<String, RivalFactionDef>,
}

fn d_truce_break_chance() -> f32 { 0.05 }

impl RivalsConfig {
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("region_rivals.json: {e}"))
    }

    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/region_rivals.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    pub fn faction(&self, id: &str) -> Option<&RivalFactionDef> {
        self.factions.get(id)
    }

    /// Goal of a faction; unknown factions or goals fall back to "hold".
    pub fn goal(&self, id: &str) -> &str {
        match self.factions.get(id).map(|f| f.goal.as_str()) {
            Some(g @ ("raid" | "trade" | "expand" | "hold" | "spread")) => g,
            _ => "hold",
        }
    }
}

fn repo_config() -> &'static RivalsConfig {
    static CFG: OnceLock<RivalsConfig> = OnceLock::new();
    CFG.get_or_init(|| {
        RivalsConfig::from_repo().unwrap_or_else(|_| RivalsConfig {
            truce_break_chance: d_truce_break_chance(),
            tribute_from_day: 0,
            factions: BTreeMap::new(),
        })
    })
}

fn nonneg(v: f32) -> f32 {
    if v.is_finite() { v.max(0.0) } else { 0.0 }
}

fn clamp01(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }
}

/// The relation with a faction; missing means "neutral".
pub fn relation<'a>(s: &'a RegionState, faction: &str) -> &'a str {
    s.relations.get(faction).map(|r| r.as_str()).unwrap_or("neutral")
}

fn set_relation(s: &mut RegionState, faction: &str, value: &str, events: &mut Vec<RegionEvent>) {
    let old = relation(s, faction).to_string();
    if old == value {
        return;
    }
    s.relations.insert(faction.to_string(), value.to_string());
    events.push(RegionEvent::RelationChanged {
        faction: faction.to_string(),
        relation: value.to_string(),
    });
}

fn set_relation_pending(s: &mut RegionState, faction: &str, value: &str) {
    if relation(s, faction) == value {
        return;
    }
    s.relations.insert(faction.to_string(), value.to_string());
    s.pending_relations.insert(faction.to_string(), value.to_string());
}

fn total_player_food(s: &RegionState) -> f32 {
    s.territories.iter().filter(|t| t.owner == "player").map(|t| t.food).sum()
}

fn take_player_food(s: &mut RegionState, mut amount: f32) -> bool {
    if !amount.is_finite() || amount < 0.0 {
        return false;
    }
    if total_player_food(s) + 1e-4 < amount {
        return false;
    }
    for t in s.territories.iter_mut().filter(|t| t.owner == "player") {
        if amount <= 0.0 {
            break;
        }
        let take = t.food.min(amount);
        t.food = nonneg(t.food - take);
        amount -= take;
    }
    true
}

fn demand_food(s: &RegionState, faction: &str) -> Option<f32> {
    s.tribute_demands.get(faction).copied().filter(|v| *v > 0.0)
}

fn clear_demand(s: &mut RegionState, faction: &str) {
    s.tribute_demands.remove(faction);
    s.tribute_due.remove(faction);
}

/// Applies one diplomacy order ("truce", "trade", "tribute", "war") using data/region_rivals.json.
pub fn apply_diplomacy(
    s: &mut RegionState,
    cfg: &RegionConfig,
    faction: &str,
    action: &str,
) -> Result<(), String> {
    apply_diplomacy_with(s, cfg, repo_config(), faction, action)
}

pub fn apply_diplomacy_with(
    s: &mut RegionState,
    _cfg: &RegionConfig,
    rcfg: &RivalsConfig,
    faction: &str,
    action: &str,
) -> Result<(), String> {
    let Some(def) = rcfg.faction(faction) else {
        return Err("unknown faction".into());
    };
    let cur = relation(s, faction).to_string();
    match action {
        "truce" => {
            // A war means a broken truce / unpaid tribute: they remember it.
            if cur == "war" {
                return Err("betrayed too recently".into());
            }
            if cur == "truce" || cur == "trade" {
                return Err("already at peace".into());
            }
            if !take_player_food(s, nonneg(def.truce_cost_food)) {
                return Err("not enough food".into());
            }
            set_relation_pending(s, faction, "truce");
            Ok(())
        }
        "trade" => {
            if !def.allows_trade {
                return Err("not a trading faction".into());
            }
            if cur != "truce" {
                return Err("need a truce first".into());
            }
            set_relation_pending(s, faction, "trade");
            Ok(())
        }
        "tribute" => {
            let Some(demand) = demand_food(s, faction) else {
                return Err("no tribute demand".into());
            };
            if !take_player_food(s, demand) {
                return Err("not enough food".into());
            }
            clear_demand(s, faction);
            let next = match cur.as_str() {
                "war" => "neutral",
                "neutral" => "truce",
                other => other,
            };
            if next != cur {
                set_relation_pending(s, faction, next);
            }
            Ok(())
        }
        "war" => {
            if cur != "war" {
                set_relation_pending(s, faction, "war");
            }
            Ok(())
        }
        _ => Err("unknown action".into()),
    }
}

fn neighbours_of(cfg: &RegionConfig, id: &str) -> Vec<String> {
    let mut out = Vec::new();
    for pair in &cfg.neighbours {
        if pair[0] == id {
            out.push(pair[1].clone());
        } else if pair[1] == id {
            out.push(pair[0].clone());
        }
    }
    out
}

/// One daily step for every rival faction. Emits events into `events`.
pub fn step_day(s: &mut RegionState, cfg: &RegionConfig, events: &mut Vec<RegionEvent>) {
    step_day_with(s, cfg, repo_config(), events);
}

pub fn step_day_with(
    s: &mut RegionState,
    cfg: &RegionConfig,
    rcfg: &RivalsConfig,
    events: &mut Vec<RegionEvent>,
) {
    // 0. Deliver relation-change toasts queued by diplomacy orders since the last tick.
    for (faction, rel) in std::mem::take(&mut s.pending_relations) {
        events.push(RegionEvent::RelationChanged { faction, relation: rel });
    }

    // 1. Unpaid tribute demands turn into war after their deadline day.
    let due_factions: Vec<String> = s.tribute_due.keys().cloned().collect();
    for faction in due_factions {
        let due = s.tribute_due.get(&faction).copied().unwrap_or(0);
        if s.day < due {
            continue;
        }
        s.tribute_due.remove(&faction);
        if s.tribute_demands.remove(&faction).is_some() && relation(s, &faction) != "war" {
            set_relation(s, &faction, "war", events);
        }
    }

    let factions: Vec<String> = rcfg.factions.keys().cloned().collect();

    // 2. Trade pacts: both sides gain a little food each day.
    for faction in &factions {
        if relation(s, faction) != "trade" {
            continue;
        }
        let Some(def) = rcfg.faction(faction) else { continue };
        let gain = nonneg(def.trade_food_per_day);
        if gain <= 0.0 {
            continue;
        }
        for t in &mut s.territories {
            if t.owner == "player" || t.owner == faction.as_str() {
                t.food = nonneg(t.food + gain);
            }
        }
    }

    // 3. Truces can break with a small daily chance.
    if rcfg.truce_break_chance > 0.0 {
        for faction in &factions {
            if relation(s, faction) != "truce" {
                continue;
            }
            if next_f32(&mut s.rng) < rcfg.truce_break_chance {
                set_relation(s, faction, "war", events);
            }
        }
    }

    // 4. Faction goals.
    for faction in &factions {
        let Some(def) = rcfg.faction(faction) else { continue };
        match rcfg.goal(faction) {
            "raid" => {
                goal_raid(s, cfg, faction, def, events);
                maybe_tribute(s, faction, def, rcfg.tribute_from_day, events);
            }
            "trade" => {}
            "spread" => goal_spread(s, cfg, faction, def),
            "expand" => {
                goal_expand(s, cfg, faction, def, events);
                maybe_tribute(s, faction, def, rcfg.tribute_from_day, events);
            }
            _ => {}
        }
    }
}

fn goal_raid(
    s: &mut RegionState,
    cfg: &RegionConfig,
    faction: &str,
    def: &RivalFactionDef,
    events: &mut Vec<RegionEvent>,
) {
    let rel = relation(s, faction);
    if rel != "war" && rel != "neutral" {
        return;
    }
    let mut best: Option<(usize, f32)> = None;
    for d in &cfg.territories {
        if s.get(&d.id).is_none_or(|t| t.owner.as_str() != faction) {
            continue;
        }
        for nid in neighbours_of(cfg, &d.id) {
            let Some(j) = cfg.territories.iter().position(|td| td.id == nid) else { continue };
            let Some(nt) = s.get(&nid) else { continue };
            if nt.owner != "player" {
                continue;
            }
            let score = nt.defence;
            if best.is_none_or(|(bj, bs)| score < bs || (score == bs && j < bj)) {
                best = Some((j, score));
            }
        }
    }
    let Some((j, _)) = best else { return };
    if next_f32(&mut s.rng) >= def.raid_chance {
        return;
    }
    let frac = clamp01(def.raid_food_frac);
    if frac <= 0.0 {
        return;
    }
    let target_id = cfg.territories[j].id.clone();
    let lost = {
        let Some(t) = s.territories.iter_mut().find(|t| t.id == target_id) else { return };
        let lost = nonneg(t.food * frac);
        t.food = nonneg(t.food - lost);
        lost
    };
    if lost <= 0.0 {
        return;
    }
    // Add the stolen food to an adjacent faction holding (or any holding of that faction).
    let mut recipient: Option<String> = None;
    for nid in neighbours_of(cfg, &target_id) {
        if s.get(&nid).is_some_and(|t| t.owner.as_str() == faction) {
            recipient = Some(nid);
            break;
        }
    }
    if recipient.is_none() {
        recipient = s.territories.iter().find(|t| t.owner.as_str() == faction).map(|t| t.id.clone());
    }
    if let Some(id) = recipient
        && let Some(t) = s.territories.iter_mut().find(|t| t.id == id)
    {
        t.food = nonneg(t.food + lost);
    }
    events.push(RegionEvent::Raided {
        faction: faction.to_string(),
        territory: target_id,
        food_lost: lost,
    });
}

fn goal_expand(
    s: &mut RegionState,
    cfg: &RegionConfig,
    faction: &str,
    def: &RivalFactionDef,
    events: &mut Vec<RegionEvent>,
) {
    // Attack a neighbouring player holding when at war: strength vs defence.
    if relation(s, faction) == "war" {
        let mut target: Option<(usize, f32)> = None;
        let mut strength = 0.0f32;
        for d in &cfg.territories {
            let Some(owner_t) = s.get(&d.id) else { continue };
            if owner_t.owner.as_str() != faction {
                continue;
            }
            let str_here = owner_t.population as f32 * nonneg(def.attack_per_pop);
            for nid in neighbours_of(cfg, &d.id) {
                let Some(j) = cfg.territories.iter().position(|td| td.id == nid) else { continue };
                let Some(nt) = s.get(&nid) else { continue };
                if nt.owner != "player" {
                    continue;
                }
                let score = nt.defence;
                if target.is_none_or(|(bj, bs)| score < bs || (score == bs && j < bj)) {
                    target = Some((j, score));
                    strength = str_here;
                } else if let Some((bj, _)) = target
                    && j == bj
                {
                    strength = strength.max(str_here);
                }
            }
        }
        if let Some((j, _)) = target
            && next_f32(&mut s.rng) < def.attack_chance
        {
            let target_id = cfg.territories[j].id.clone();
            if let Some(t) = s.territories.iter_mut().find(|t| t.id == target_id) {
                if strength > t.defence + 1e-4 {
                    t.owner = faction.to_string();
                    t.defence = 0.0;
                    t.horde = 0.0;
                    t.threat = 0.0;
                    t.leader = None;
                    t.focus = "balanced".to_string();
                    events.push(RegionEvent::OwnerChanged {
                        territory: target_id,
                        from: "player".to_string(),
                        to: faction.to_string(),
                    });
                } else {
                    t.defence = nonneg(t.defence - strength * nonneg(def.attack_defence_loss));
                }
            }
        }
    }

    // More takeover pressure: weak "none"/zombies neighbours fall.
    let n = cfg.territories.len();
    for i in 0..n {
        let id = cfg.territories[i].id.clone();
        let Some(src) = s.get(&id) else { continue };
        if src.owner.as_str() != faction || src.population < def.expand_min_pop {
            continue;
        }
        let pop = src.population;
        let mut best: Option<(usize, f32)> = None;
        for nid in neighbours_of(cfg, &id) {
            let Some(j) = cfg.territories.iter().position(|td| td.id == nid) else { continue };
            let Some(nt) = s.get(&nid) else { continue };
            let weak = (nt.owner == "none" || nt.owner == "zombies")
                && nt.horde <= def.expand_max_horde;
            if !weak {
                continue;
            }
            let score = nt.defence + nt.horde;
            if best.is_none_or(|(bj, bs)| score < bs || (score == bs && j < bj)) {
                best = Some((j, score));
            }
        }
        let Some((j, _)) = best else { continue };
        if next_f32(&mut s.rng) >= def.attack_chance {
            continue;
        }
        let jid = cfg.territories[j].id.clone();
        if let Some(t) = s.territories.iter_mut().find(|t| t.id == jid) {
            let from = t.owner.clone();
            let new_pop = (pop / 4).max(3);
            t.owner = faction.to_string();
            t.population = new_pop;
            t.defence = 0.0;
            t.food = new_pop as f32;
            t.horde = 0.0;
            t.threat = 0.0;
            t.leader = None;
            t.focus = "balanced".to_string();
            events.push(RegionEvent::OwnerChanged {
                territory: jid,
                from,
                to: faction.to_string(),
            });
        }
    }
}

fn maybe_tribute(
    s: &mut RegionState,
    faction: &str,
    def: &RivalFactionDef,
    from_day: i32,
    events: &mut Vec<RegionEvent>,
) {
    if def.tribute_chance <= 0.0 || def.tribute_food <= 0.0 || s.day < from_day {
        return;
    }
    let rel = relation(s, faction);
    if rel == "truce" || rel == "trade" {
        return;
    }
    if demand_food(s, faction).is_some() {
        return;
    }
    if !s.territories.iter().any(|t| t.owner == "player") {
        return;
    }
    if next_f32(&mut s.rng) >= def.tribute_chance {
        return;
    }
    let food = nonneg(def.tribute_food);
    s.tribute_demands.insert(faction.to_string(), food);
    let due = s.day + def.tribute_days.max(1) as i32;
    s.tribute_due.insert(faction.to_string(), due);
    events.push(RegionEvent::TributeDemand { faction: faction.to_string(), food });
}

/// Spread goal (v3 W6, "the dead grow around them"): the faction's own land lowers its threat,
/// and one neighbouring territory it does not hold may gain horde. Never trades, never demands tribute.
fn goal_spread(s: &mut RegionState, cfg: &RegionConfig, faction: &str, def: &RivalFactionDef) {
    let mine: Vec<String> = cfg
        .territories
        .iter()
        .filter(|d| s.get(&d.id).is_some_and(|t| t.owner == faction))
        .map(|d| d.id.clone())
        .collect();
    let drop = nonneg(def.spread_threat_drop);
    if drop > 0.0 {
        for t in s.territories.iter_mut().filter(|t| mine.contains(&t.id)) {
            t.threat = nonneg(t.threat - drop);
        }
    }
    // Always roll once a day, so the stream of random numbers does not depend on the land held.
    let roll_hit = next_f32(&mut s.rng) < clamp01(def.spread_chance);
    let add = nonneg(def.spread_horde);
    if !roll_hit || add <= 0.0 {
        return;
    }
    // Pick the neighbour with the least horde (config order breaks ties), so the dead spread out.
    let mut target: Option<(usize, f32, String)> = None;
    for id in &mine {
        for nid in neighbours_of(cfg, id) {
            if mine.contains(&nid) {
                continue;
            }
            let Some(j) = cfg.territories.iter().position(|td| td.id == nid) else { continue };
            let Some(nt) = s.get(&nid) else { continue };
            let score = nt.horde;
            if target.as_ref().is_none_or(|(bj, bs, _)| score < *bs || (score == *bs && j < *bj)) {
                target = Some((j, score, nid.clone()));
            }
        }
    }
    if let Some((_, _, nid)) = target
        && let Some(t) = s.territories.iter_mut().find(|t| t.id == nid)
    {
        t.horde += add;
    }
}
