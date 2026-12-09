//! Stateful camp-nights simulation: rhythm, warning, attacks, breach, and save/load.

use glam::Vec3;

use crate::blood_moon::BloodMoon;

use super::config::CampNightsConfig;
use super::learning::{SiegeLearningConfig, SiegeSide};
use super::state::{CampNightHud, CampNightsSave, NightKind};

mod blood;
mod construct;
mod tick;

/// Pure camp-nights state machine updated once per frame.
#[derive(Clone, Debug)]
pub struct CampNights {
    cfg: CampNightsConfig,
    save: CampNightsSave,
    test_mode: bool,
    attack: Option<(NightKind, bool)>,
    timer: f32,
    attackers: Vec<u64>,
    /// Probe attackers that have started their one bang (`probeBangsOnce`); cleared per night.
    banged: Vec<u64>,
    spawned: bool,
    breach: bool,
    warned: bool,
    hud: Option<CampNightHud>,
    map: Option<String>,
    smoke: bool,
    anchor: Option<Vec3>,
    learn_cfg: SiegeLearningConfig,
    side_defences: [f32; 4],
    siege_hits: [f32; 4],
    siege_undefended: [f32; 4],
    active_focus: Option<SiegeSide>,
    recorded_this_siege: bool,
    /// V10-W3: Blood Moon waves, heat, red sky and dawn reward on top of the siege rhythm.
    blood: BloodMoon,
}

impl CampNights {
    fn clear_attack(&mut self) {
        self.attack = None;
        self.timer = 0.0;
        self.attackers.clear();
        self.banged.clear();
        self.spawned = false;
        self.active_focus = None;
    }
}
