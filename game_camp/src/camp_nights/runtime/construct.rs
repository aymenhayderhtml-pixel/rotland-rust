//! Building the camp-nights controller, its accessors, and forced-night setup.

use glam::Vec3;

use super::super::config::CampNightsConfig;
use super::super::learning::{SiegeLearningConfig, SiegeMemory, SiegeSide};
use super::super::rules::night_day;
use super::super::state::{CampNightHud, CampNightsSave, NightKind};
use super::CampNights;
use crate::blood_moon::{BloodMoon, BloodMoonConfig};

impl CampNights {
    /// Creates a new camp-nights controller with the given config.
    pub fn new(cfg: CampNightsConfig) -> Self {
        let learn_cfg = SiegeLearningConfig::from_repo().unwrap_or_default();
        Self {
            cfg, save: CampNightsSave::default(), test_mode: false, attack: None, timer: 0.0,
            attackers: Vec::new(), banged: Vec::new(), spawned: false, breach: false, warned: false,
            hud: None, map: None, smoke: false, anchor: None,
            learn_cfg, side_defences: [0.0; 4], siege_hits: [0.0; 4], siege_undefended: [0.0; 4],
            active_focus: None, recorded_this_siege: false,
            blood: BloodMoon::new(BloodMoonConfig::from_repo().unwrap_or_default()),
        }
    }

    pub fn config(&self) -> &CampNightsConfig { &self.cfg }
    pub fn siege_memory(&self) -> &SiegeMemory { &self.save.learning }
    pub fn set_side_defences(&mut self, defences: [f32; 4]) { self.side_defences = defences; }
    pub fn set_next_siege_focus(&mut self, side: Option<SiegeSide>) {
        self.save.learning.next_focus = side;
        self.active_focus = side;
    }
    pub fn next_siege_focus(&self) -> Option<SiegeSide> {
        self.save.learning.next_focus
    }
    pub fn attack_focus_side(&self) -> Option<SiegeSide> {
        self.active_focus.or(self.save.learning.next_focus)
    }
    /// Short pre-siege hint text (e.g. `"They are coming from the east gate"`) during warning or pending siege.
    pub fn pre_siege_hint(&self) -> Option<String> {
        let pending_siege = matches!(self.attack, Some((NightKind::Siege, false)));
        if !self.warned && !pending_siege {
            return None;
        }
        let side = self
            .active_focus
            .or(self.save.learning.next_focus)
            .unwrap_or_else(|| self.save.learning.pick_focus(&self.side_defences, &self.learn_cfg));
        Some(self.learn_cfg.format_hint(side))
    }
    pub fn set_test_mode(&mut self, on: bool) { self.test_mode = on; }
    pub fn attack_kind(&self) -> Option<NightKind> { self.attack.map(|(k, _)| k) }
    pub fn attack_active(&self) -> bool { matches!(self.attack, Some((_, true))) }
    pub fn attackers(&self) -> &[u64] { &self.attackers }
    pub fn hud(&self) -> Option<&CampNightHud> { self.hud.as_ref() }
    pub fn map_warning(&self) -> Option<&str> { self.map.as_deref() }
    pub fn red_smoke(&self) -> bool { self.smoke }
    pub fn traders_open(&self) -> bool { !self.breach }
    pub fn camp_safe(&self) -> bool { !self.breach }
    pub fn guard_anchor(&self) -> Option<Vec3> { self.anchor }

    /// Registers the spawned attacker zombie IDs for the current started attack.
    pub fn set_attackers(&mut self, ids: Vec<u64>) {
        self.attackers = ids;
        self.banged.clear();
        self.spawned = true;
    }

    /// Forces tonight (relative to `(day, hour)`) to run as a probe or siege.
    pub fn force_tonight(&mut self, kind: NightKind, day: i32, hour: f32) {
        let nd = night_day(day, hour);
        let every = self.cfg.siege_every_nights.max(1);
        self.save.next_siege_day = match kind {
            NightKind::Siege => nd,
            NightKind::Probe => nd + every,
        };
        self.save.last_night_day = nd - 1;
        self.clear_attack();
        self.warned = false;
    }

    /// Starts an immediate active siege with already-spawned attacker IDs (used by scene `setup.siege_count`).
    pub fn start_siege_with_attackers(&mut self, day: i32, hour: f32, ids: Vec<u64>) {
        let nd = night_day(day, hour);
        let every = self.cfg.siege_every_nights.max(1);
        self.save.last_night_day = nd;
        self.save.next_siege_day = nd + every;
        self.clear_attack();
        let focus = self
            .save
            .learning
            .next_focus
            .unwrap_or_else(|| self.save.learning.pick_focus(&self.side_defences, &self.learn_cfg));
        self.active_focus = Some(focus);
        self.save.learning.next_focus = Some(focus);
        self.siege_hits = [0.0; 4];
        self.siege_undefended = [0.0; 4];
        self.recorded_this_siege = false;
        self.attack = Some((NightKind::Siege, true));
        self.set_attackers(ids);
        self.warned = false;
    }
}
