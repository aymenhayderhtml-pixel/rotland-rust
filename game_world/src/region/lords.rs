//! Horde Lords (v3 Wave 4): named elite zombies that lead big hordes on the region map.
//! Rules: a zombie horde at or above a size raises a lord (unique name); the lord follows its
//! horde when it migrates, its horde grows a bit faster and its threat push is bigger; killing
//! it (live, `slay`) cuts that territory's horde by a fraction. Numbers and names come from
//! `data/region_lords.json`.

use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::config::RegionConfig;
use super::state::{RegionEvent, RegionState};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HordeLord {
    pub name: String,
    /// Territory id where the lord's horde is now.
    pub territory: String,
    /// Live-boss strength scale (1.0 = base).
    pub strength: f32,
}

/// data/region_lords.json: the lord names and tuning numbers.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LordsConfig {
    /// Zombie horde size at which a lord rises in a territory.
    pub rise_horde: f32,
    /// Extra daily horde growth a lord's territory gets, as a fraction of `hordeGrowth`.
    pub growth_bonus: f32,
    /// Threat push multiplier for a lord's horde (1.0 = same as a plain horde).
    pub threat_mult: f32,
    /// Strength of a fresh lord (1.0 = base boss).
    pub base_strength: f32,
    /// Extra strength per horde point above the rise threshold.
    pub strength_per_horde: f32,
    /// Upper clamp for a lord's strength.
    pub max_strength: f32,
    /// Fraction of the territory's horde cut when its lord is killed.
    pub slain_cut_frac: f32,
    /// Unique lord names, in the order new lords take them.
    pub names: Vec<String>,
}

// data: region_lords.json
impl Default for LordsConfig {
    fn default() -> Self {
        Self {
            rise_horde: 8.0,
            growth_bonus: 0.20,
            threat_mult: 1.20,
            base_strength: 1.0,
            strength_per_horde: 0.04,
            max_strength: 2.0,
            slain_cut_frac: 0.35,
            names: vec![
                "Marrow Jack".into(),
                "The Hollow King".into(),
                "Old Biter".into(),
                "The Pale Warden".into(),
                "Cinder Maw".into(),
                "Salt Tooth".into(),
                "Gristle".into(),
                "The Lame Bishop".into(),
                "Ash Baroness".into(),
                "Grub".into(),
            ],
        }
    }
}

impl LordsConfig {
    pub fn from_json(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|e| format!("region_lords.json: {e}"))
    }

    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/region_lords.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }
}

fn repo_config() -> &'static LordsConfig {
    static CFG: OnceLock<LordsConfig> = OnceLock::new();
    CFG.get_or_init(|| LordsConfig::from_repo().unwrap_or_default())
}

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
    if v.is_finite() { v.max(0.0) } else { 0.0 }
}

fn clamp01(v: f32) -> f32 {
    if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 }
}

/// The lord whose horde is in `territory`, if any.
pub fn lord_in<'a>(s: &'a RegionState, territory: &str) -> Option<&'a HordeLord> {
    s.lords.iter().find(|l| l.territory == territory)
}

/// One daily pass of the Horde Lords rules. Called at the end of `tick::tick_day`, after the
/// hordes grew, migrated and pushed their threat.
pub fn step_day(s: &mut RegionState, cfg: &RegionConfig, events: &mut Vec<RegionEvent>) {
    step_day_with(s, cfg, repo_config(), events);
}

/// `step_day` with an explicit config (for tests).
pub fn step_day_with(
    s: &mut RegionState,
    cfg: &RegionConfig,
    lcfg: &LordsConfig,
    events: &mut Vec<RegionEvent>,
) {
    // 1. A lord follows its horde when it migrates (HordeMoved from -> to).
    let moved: Vec<(String, String)> = events
        .iter()
        .filter_map(|e| match e {
            RegionEvent::HordeMoved { from, to, .. } => Some((from.clone(), to.clone())),
            _ => None,
        })
        .collect();
    for (from, to) in moved {
        if s.lords.iter().any(|l| l.territory == to) {
            continue;
        }
        for l in &mut s.lords {
            if l.territory == from {
                l.territory = to.clone();
            }
        }
    }

    // 2. A lord whose territory has no horde left (taken over, cleared) is gone.
    {
        let territories = &s.territories;
        s.lords.retain(|l| {
            territories
                .iter()
                .any(|t| t.id == l.territory && t.horde > 0.0)
        });
    }

    // 3. A lord's horde grows a bit faster.
    let bonus = cfg.horde_growth.max(0.0) * nonneg(lcfg.growth_bonus);
    if bonus > 0.0 {
        for t in &mut s.territories {
            if t.owner == "zombies" && s.lords.iter().any(|l| l.territory == t.id) {
                t.horde = nonneg(t.horde + bonus);
            }
        }
    }

    // 4. Zombie hordes big enough raise a lord with the next unused name.
    if lcfg.rise_horde > 0.0 {
        let rise = lcfg.rise_horde;
        let min_strength = lcfg.base_strength.min(lcfg.max_strength);
        let max_strength = lcfg.base_strength.max(lcfg.max_strength);
        let mut fresh: Vec<(String, String, f32)> = Vec::new();
        for t in &s.territories {
            if t.owner != "zombies" || t.horde < rise {
                continue;
            }
            if s.lords.iter().any(|l| l.territory == t.id) {
                continue;
            }
            let taken = |name: &str| {
                s.lords.iter().any(|l| l.name == name)
                    || fresh.iter().any(|(n, _, _)| n == name)
            };
            let Some(name) = lcfg.names.iter().find(|n| !taken(n.as_str())).cloned() else {
                continue;
            };
            let raw = lcfg.base_strength + (t.horde - rise).max(0.0) * nonneg(lcfg.strength_per_horde);
            let strength = if raw.is_finite() {
                raw.clamp(min_strength, max_strength)
            } else {
                lcfg.base_strength
            };
            fresh.push((name, t.id.clone(), strength));
        }
        for (name, territory, strength) in fresh {
            s.lords.push(HordeLord { name: name.clone(), territory: territory.clone(), strength });
            events.push(RegionEvent::LordRose { name, territory });
        }
    }

    // 5. A lord's horde pushes threat harder on its own and next-door territories.
    let push = cfg.threat_per_horde.max(0.0) * nonneg(lcfg.threat_mult - 1.0);
    if push > 0.0 {
        for i in 0..s.territories.len() {
            if s.territories[i].owner == "zombies" {
                continue;
            }
            let mut lord_horde = 0.0f32;
            if s.lords.iter().any(|l| l.territory == s.territories[i].id) {
                lord_horde += s.territories[i].horde;
            }
            for_each_neighbour(cfg, i, |j| {
                let t = &s.territories[j];
                if t.horde > 0.0 && s.lords.iter().any(|l| l.territory == t.id) {
                    lord_horde += t.horde;
                }
            });
            if lord_horde <= 0.0 {
                continue;
            }
            let t = &mut s.territories[i];
            t.threat = clamp01(t.threat + lord_horde * push);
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
    }
}

/// Kills the named lord: cuts its territory's horde by the data fraction, removes the lord and
/// returns the `LordSlain` event (None when no lord has that name).
pub fn slay(s: &mut RegionState, name: &str) -> Option<RegionEvent> {
    slay_with(s, repo_config(), name)
}

/// `slay` with an explicit config (for tests).
pub fn slay_with(s: &mut RegionState, lcfg: &LordsConfig, name: &str) -> Option<RegionEvent> {
    let i = s.lords.iter().position(|l| l.name == name)?;
    let lord = s.lords.remove(i);
    let cut = if lcfg.slain_cut_frac.is_finite() {
        lcfg.slain_cut_frac.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if let Some(t) = s.territories.iter_mut().find(|t| t.id == lord.territory) {
        t.horde = nonneg(t.horde * (1.0 - cut));
    }
    Some(RegionEvent::LordSlain { name: lord.name, territory: lord.territory })
}
