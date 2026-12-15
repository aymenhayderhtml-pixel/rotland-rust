//! V3 W2 link: connects the region map to the real game (reclaimed towns, camp defence,
//! camp threat warnings/sieges) and to the living-world towns (overrun/reclaim).

use std::sync::{Mutex, MutexGuard, OnceLock};

use serde::Deserialize;

use super::RegionPlay;
use crate::app::state::{ActorsState, UiState};
use crate::hud::NotificationKind;
use crate::play::PlayState;

/// Numbers from `data/region_link.json`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RegionLinkConfig {
    /// Territory id of the home camp.
    pub camp_territory: String,
    /// Defence added each day per built wall level.
    pub defence_per_wall_level: f32,
    /// Defence added each day per built guard level.
    pub defence_per_guard_level: f32,
    /// Defence added each day per living camp member.
    pub defence_per_member: f32,
    /// Upper limit of the camp territory's defence.
    pub camp_defence_max: f32,
    /// Threat at or above which the scouts warn about a gathering horde.
    pub threat_warn: f32,
    /// Threat at or above which a camp siege starts that night.
    pub threat_siege: f32,
    /// Living-world town threat after the player reclaims its region territory.
    pub town_reclaim_threat: f64,
}

impl Default for RegionLinkConfig {
    fn default() -> Self {
        Self {
            camp_territory: "camp".into(), // data: region_link.json campTerritory
            defence_per_wall_level: 0.12,   // data: region_link.json defencePerWallLevel
            defence_per_guard_level: 0.08,  // data: region_link.json defencePerGuardLevel
            defence_per_member: 0.03,       // data: region_link.json defencePerMember
            camp_defence_max: 1.5,          // data: region_link.json campDefenceMax
            threat_warn: 0.50,              // data: region_link.json threatWarn
            threat_siege: 0.75,             // data: region_link.json threatSiege
            town_reclaim_threat: 0.2,       // data: region_link.json townReclaimThreat
        }
    }
}

impl RegionLinkConfig {
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/region_link.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    fn validate(&self) -> Result<(), String> {
        let finite = [
            self.defence_per_wall_level,
            self.defence_per_guard_level,
            self.defence_per_member,
            self.camp_defence_max,
            self.threat_warn,
            self.threat_siege,
            self.town_reclaim_threat as f32,
        ]
        .iter()
        .all(|v| v.is_finite());
        if !finite {
            return Err("region_link numbers must be finite".into());
        }
        if self.defence_per_wall_level < 0.0
            || self.defence_per_guard_level < 0.0
            || self.defence_per_member < 0.0
            || self.camp_defence_max < 0.0
        {
            return Err("defence weights must be 0 or more".into());
        }
        if self.threat_warn <= 0.0 || self.threat_siege < self.threat_warn {
            return Err("threatSiege must be at or above threatWarn".into());
        }
        Ok(())
    }
}

/// Threat band of the home camp territory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ThreatTier {
    Calm = 0,
    Warn = 1,
    Siege = 2,
}

/// Which threat band `threat` falls into for the given thresholds.
pub fn threat_tier(threat: f32, warn: f32, siege: f32) -> ThreatTier {
    if !threat.is_finite() || threat <= 0.0 {
        return ThreatTier::Calm;
    }
    let warn = if warn.is_finite() { warn.max(0.0) } else { f32::MAX };
    let siege = if siege.is_finite() { siege.max(warn) } else { f32::MAX };
    if siege > 0.0 && threat >= siege {
        ThreatTier::Siege
    } else if warn > 0.0 && threat >= warn {
        ThreatTier::Warn
    } else {
        ThreatTier::Calm
    }
}

/// Defence the real camp contributes for its built walls, guard level and members.
pub fn camp_defence(cfg: &RegionLinkConfig, walls: u8, guards: u8, members: u32) -> f32 {
    let sum = f32::from(walls) * cfg.defence_per_wall_level
        + f32::from(guards) * cfg.defence_per_guard_level
        + members as f32 * cfg.defence_per_member;
    if !sum.is_finite() {
        return 0.0;
    }
    sum.clamp(0.0, cfg.camp_defence_max.max(0.0))
}

static CONFIG: OnceLock<RegionLinkConfig> = OnceLock::new();

fn link_config() -> &'static RegionLinkConfig {
    CONFIG.get_or_init(|| match RegionLinkConfig::from_repo() {
        Ok(cfg) => cfg,
        Err(e) => {
            log::warn!("data/region_link.json not loaded, using built-in defaults: {e}");
            RegionLinkConfig::default()
        }
    })
}

#[derive(Default)]
struct LinkRuntime {
    last_day: i32,
    alert_tier: u8,
    siege_tier: u8,
    camp_fallen: bool,
}

impl LinkRuntime {
    fn reset(&mut self) {
        self.alert_tier = 0;
        self.siege_tier = 0;
        self.camp_fallen = false;
    }
}

static RUNTIME: OnceLock<Mutex<LinkRuntime>> = OnceLock::new();

fn runtime_for(day: i32) -> MutexGuard<'static, LinkRuntime> {
    let mutex = RUNTIME.get_or_init(|| Mutex::new(LinkRuntime::default()));
    let mut rt = mutex.lock().unwrap_or_else(|e| e.into_inner());
    if day <= 0 || day < rt.last_day {
        rt.reset();
    }
    rt.last_day = day;
    rt
}

/// Called after each region daily tick from `RegionPlay::advance`: sends the scouts warning.
pub(crate) fn after_tick(state: &game::region::RegionState, on_line: &mut impl FnMut(String)) {
    let link = link_config();
    let Some(t) = state.get(&link.camp_territory) else {
        return;
    };
    let tier = threat_tier(t.threat, link.threat_warn, link.threat_siege) as u8;
    let mut warn = false;
    {
        let mut rt = runtime_for(state.day);
        if t.owner != "zombies" && tier >= ThreatTier::Warn as u8 && rt.alert_tier < ThreatTier::Warn as u8 {
            warn = true;
        }
        rt.alert_tier = if t.owner == "zombies" { ThreatTier::Calm as u8 } else { tier };
    }
    if warn {
        on_line("Scouts: a horde is gathering near camp".to_string());
    }
}

/// Sets the region territory containing `(x, z)` to the player (town reclaim success).
pub(crate) fn mark_town_reclaimed(region: &mut RegionPlay, x: f32, z: f32) {
    let Some(cfg) = region.cfg.as_ref() else {
        return;
    };
    let Some(id) = region.state.territory_at(cfg, x, z).map(|t| t.id.clone()) else {
        return;
    };
    if let Some(t) = region.state.territories.iter_mut().find(|t| t.id == id) {
        t.owner = "player".into();
        t.horde = 0.0;
        t.threat = 0.0;
    }
}

/// Once per frame: camp defence each morning, living-world town overrun/reclaim sync,
/// threat warning/siege hooks.
pub(crate) fn sync_frame(
    region: &mut RegionPlay,
    play_state: &mut PlayState,
    actors: &ActorsState,
    ui: &mut UiState,
    morning: bool,
    day: i32,
    hour: f32,
) {
    if region.cfg.is_none() {
        return;
    }
    let link = link_config();

    if morning {
        let levels = play_state.camp.levels();
        let members = crate::camp_jobs_play::view(actors).map_or(0, |v| v.workers.len() as u32);
        let add = camp_defence(link, levels.walls, levels.guards, members);
        let camp_id = link.camp_territory.as_str();
        if let Some(t) = region.state.territories.iter_mut().find(|t| t.id == camp_id)
            && t.owner != "zombies"
        {
            t.defence = (t.defence + add).clamp(0.0, link.camp_defence_max);
        }
    }

    // Living-world towns follow their region territory owner (overrun on zombies, reclaimed on player).
    let town_ids: Vec<String> = play_state
        .camp
        .living_cfg
        .towns
        .iter()
        .map(|t| t.id.clone())
        .collect();
    for id in town_ids {
        let owner = region.state.get(&id).map(|t| t.owner.clone());
        match owner.as_deref() {
            Some("zombies") => {
                if !play_state.camp.living.is_overrun(&id) {
                    let level = play_state.camp.threat_cfg.overrun_at;
                    play_state.camp.living.overrun_town(&id, level);
                }
            }
            Some("player") if play_state.camp.living.is_overrun(&id) => {
                play_state.camp.living.reclaim_town(&id, link.town_reclaim_threat);
            }
            _ => {}
        }
    }
    let closed = play_state.camp.living.is_overrun(&play_state.camp.living_cfg.trader_town);
    play_state.camp.trader.set_closed(closed);

    // Camp threat: fallen to zombies starts the biggest siege; high threat starts a siege that night.
    let Some(t) = region.state.get(&link.camp_territory) else {
        return;
    };
    let tier = threat_tier(t.threat, link.threat_warn, link.threat_siege) as u8;
    let fallen = t.owner == "zombies";
    let mut start_siege = false;
    let mut fallen_now = false;
    {
        let mut rt = runtime_for(region.state.day);
        if fallen {
            if !rt.camp_fallen {
                rt.camp_fallen = true;
                fallen_now = true;
                start_siege = true;
            }
            rt.siege_tier = ThreatTier::Calm as u8;
        } else {
            rt.camp_fallen = false;
            if tier >= ThreatTier::Siege as u8 && rt.siege_tier < ThreatTier::Siege as u8 {
                start_siege = true;
            }
            rt.siege_tier = tier;
        }
    }
    if fallen_now {
        ui.hud.notify("The camp has fallen".to_string(), NotificationKind::Danger);
    }
    if start_siege {
        crate::app::frame_siege::start_region_siege(play_state, day, hour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn threat_tier_follows_thresholds() {
        assert_eq!(threat_tier(0.0, 0.5, 0.75), ThreatTier::Calm);
        assert_eq!(threat_tier(0.49, 0.5, 0.75), ThreatTier::Calm);
        assert_eq!(threat_tier(0.50, 0.5, 0.75), ThreatTier::Warn);
        assert_eq!(threat_tier(0.74, 0.5, 0.75), ThreatTier::Warn);
        assert_eq!(threat_tier(0.75, 0.5, 0.75), ThreatTier::Siege);
        assert_eq!(threat_tier(1.0, 0.5, 0.75), ThreatTier::Siege);
        assert_eq!(threat_tier(f32::NAN, 0.5, 0.75), ThreatTier::Calm);
        assert_eq!(threat_tier(-1.0, 0.5, 0.75), ThreatTier::Calm);
    }

    #[test]
    fn camp_defence_sums_weights_and_caps() {
        let cfg = RegionLinkConfig::default();
        assert_eq!(camp_defence(&cfg, 0, 0, 0), 0.0);
        let two = camp_defence(&cfg, 2, 1, 4);
        let want = 2.0 * cfg.defence_per_wall_level
            + cfg.defence_per_guard_level
            + 4.0 * cfg.defence_per_member;
        assert!((two - want).abs() < 1e-5);
        assert_eq!(camp_defence(&cfg, 99, 99, 9999), cfg.camp_defence_max);
    }

    #[test]
    fn config_parses_camel_case_and_defaults() {
        let cfg = RegionLinkConfig::from_json(r#"{"threatWarn": 0.3, "threatSiege": 0.6}"#).unwrap();
        assert_eq!(cfg.threat_warn, 0.3);
        assert_eq!(cfg.threat_siege, 0.6);
        assert_eq!(cfg.camp_territory, "camp");
        assert!(RegionLinkConfig::from_json(r#"{"threatWarn": 0.8, "threatSiege": 0.4}"#).is_err());
    }
}
