//! Shared data types for the pure camp-nights simulation.

use glam::Vec3;
use serde::{Deserialize, Serialize};

use super::learning::SiegeMemory;

/// Type of camp-night attack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NightKind {
    Probe,
    Siege,
}

/// Persistent camp-night schedule, breach state, and S16 siege memory stored in save files.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CampNightsSave {
    pub next_siege_day: i32,
    pub last_night_day: i32,
    pub pending_yard: bool,
    pub breached: bool,
    #[serde(default)]
    pub learning: SiegeMemory,
}

/// Snapshot of one living zombie near the camp for a single simulation tick.
#[derive(Clone, Copy, Debug)]
pub struct NightZombie<'a> {
    pub id: u64,
    pub kind: &'a str,
    pub position: Vec3,
    pub banging: bool,
}

/// Inputs passed into `CampNights::tick` once per frame.
#[derive(Clone, Copy, Debug)]
pub struct CampNightInput<'a> {
    pub dt: f32,
    pub day: i32,
    pub hour: f32,
    pub camp_center: Vec3,
    pub camp_yaw: f32,
    pub wall_radius: f32,
    pub player: Vec3,
    pub walls_level: u8,
    pub wall_hp: f32,
    pub wall_hp_max: f32,
    pub zombies: &'a [NightZombie<'a>],
}

/// Events emitted by `CampNights::tick` for spawning, damage, and HUD notices.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum CampNightEvent {
    WarningStarted {
        hours_left: f32,
    },
    SpawnAttack {
        kind: NightKind,
        size: usize,
        brutes: usize,
        spawn_dist: f32,
    },
    SpawnYard {
        size: usize,
    },
    AwayResolved {
        kind: NightKind,
        wall_damage: f32,
    },
    WallsBreached,
    YardCleared,
    AttackOver {
        kind: NightKind,
    },
    /// V10-W3: dusk on a Blood Moon night (red sky, HUD warning).
    BloodMoonDusk,
    /// V10-W3: one Blood Moon wave (already capped by the awake limit).
    BloodWave {
        wave: usize,
        size: usize,
        specials: usize,
        spawn_dist: f32,
    },
    /// V10-W3: the Blood Moon ended at dawn; `reward` = the crate waits at the camp gate.
    BloodMoonEnded {
        reward: bool,
    },
}

/// Movement/attack directive issued to an active night attacker.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AttackerOrder {
    BangAt(Vec3),
    EnterYard(Vec3),
}

/// Output of one `CampNights::tick` call.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CampNightOut {
    pub events: Vec<CampNightEvent>,
    pub wall_damage: f32,
    pub orders: Vec<(u64, AttackerOrder)>,
}

/// HUD status banner state produced by `CampNights`.
#[derive(Clone, Debug, PartialEq)]
pub struct CampNightHud {
    pub text: String,
    pub wall_fraction: Option<f32>,
    pub danger: bool,
}
