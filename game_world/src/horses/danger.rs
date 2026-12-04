//! R53: one horse's health, mood and flee rules. Pure: no game code, no text.
//! Every change is reported as a `HorseEvent`; the caller decides what to show.

use std::path::Path;

use serde::{Deserialize, Serialize};

use super::config::HorseConfig;

/// Danger and healing numbers (`data/horse_danger.json`, plus `fleeSeconds` and `maxHealth` from `data/horse.json`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DangerConfig {
    pub badly_hurt_below: f32,
    pub throw_damage: f32,
    pub get_up_seconds: f32,
    pub flee_clear_m: f32,
    pub feed_heal_hp: f32,
    pub bandage_heal_hp: f32,
    /// Health per second while the horse stands in its stable (R59-02).
    pub stable_heal_per_second: f32,
    pub bandage_item: String,
    pub dead_body_seconds: f32,
    pub hurt_clip_cooldown_sec: f32,
    pub flee_seconds: f32,
    pub max_health: f32,
}

impl Default for DangerConfig {
    fn default() -> Self {
        let horse = HorseConfig::default();
        Self {
            // data: horse_danger.json badlyHurtBelow
            badly_hurt_below: 30.0,
            // data: horse_danger.json throwDamage
            throw_damage: 10.0,
            // data: horse_danger.json getUpSeconds
            get_up_seconds: 1.0,
            // data: horse_danger.json fleeClearM
            flee_clear_m: 40.0,
            // data: horse_danger.json feedHealHp
            feed_heal_hp: 10.0,
            // data: horse_danger.json bandageHealHp
            bandage_heal_hp: 60.0,
            // data: horse_danger.json stableHealPerSecond
            stable_heal_per_second: 3.0,
            bandage_item: "bandage".to_string(),
            // data: horse_danger.json deadBodySeconds
            dead_body_seconds: 60.0,
            // data: horse_danger.json hurtClipCooldownSec
            hurt_clip_cooldown_sec: 1.0,
            // data: horse.json fleeSeconds (copied from HorseConfig::default)
            flee_seconds: horse.flee_seconds,
            // data: horse.json maxHealth (copied from HorseConfig::default)
            max_health: horse.max_health,
        }
    }
}

impl DangerConfig {
    /// Parses the danger numbers from JSON text (`flee_seconds` and `max_health` keep their defaults).
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Loads `data/horse_danger.json` and takes `fleeSeconds` and `maxHealth` from `data/horse.json`.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::try_repo_path("data/horse_danger.json")
            .map_err(|e| format!("data/horse_danger.json: {e}"))?;
        Self::from_file(&path)
    }

    fn from_file(path: &Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("Could not open {}: {e}", path.display()))?;
        let mut cfg: Self = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let horse = HorseConfig::from_repo()?;
        cfg.flee_seconds = horse.flee_seconds;
        cfg.max_health = horse.max_health;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Checks that every value is in a playable range.
    pub fn validate(&self) -> Result<(), String> {
        let valid = self.max_health > 0.0
            && self.badly_hurt_below > 0.0
            && self.badly_hurt_below < self.max_health
            && self.throw_damage >= 0.0
            && self.get_up_seconds >= 0.0
            && self.flee_clear_m >= 0.0
            && self.feed_heal_hp >= 0.0
            && self.bandage_heal_hp >= 0.0
            && self.stable_heal_per_second >= 0.0
            && !self.bandage_item.is_empty()
            && self.dead_body_seconds > 0.0
            && self.hurt_clip_cooldown_sec >= 0.0
            && self.flee_seconds >= 0.0;
        if !valid {
            return Err("data/horse_danger.json has a value out of range".to_string());
        }
        Ok(())
    }
}

/// Damage the rider takes when thrown.
pub fn throw_damage(cfg: &DangerConfig) -> f32 {
    cfg.throw_damage
}

/// Seconds the rider needs to get up after a throw.
pub fn get_up_seconds(cfg: &DangerConfig) -> f32 {
    cfg.get_up_seconds
}

/// Mood of one horse. `Dead` is final.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorseMood {
    Calm,
    Fleeing,
    Dead,
}

/// Something that happened to a horse's health. Only the HUD and notice code turns these into text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HorseEvent {
    Hit,
    BadlyHurt,
    Thrown,
    FleeStart,
    FleeEnd,
    Died,
    FedHeal,
    BandageHeal,
    BodyGone,
}

/// Health, mood and timers of one horse.
#[derive(Clone, Debug, PartialEq)]
pub struct HorseHealth {
    pub hp: f32,
    pub max: f32,
    pub mood: HorseMood,
    /// Seconds spent fleeing so far.
    pub flee_s: f32,
    /// Seconds left before the dead body is removed.
    pub body_s: f32,
    /// Seconds until another hurt clip may play.
    pub hurt_clip_cd: f32,
}

impl Default for HorseHealth {
    fn default() -> Self {
        Self { hp: 0.0, max: 0.0, mood: HorseMood::Calm, flee_s: 0.0, body_s: 0.0, hurt_clip_cd: 0.0 }
    }
}

impl HorseHealth {
    /// A healthy, calm horse at full health.
    pub fn new(cfg: &DangerConfig) -> Self {
        Self { hp: cfg.max_health, max: cfg.max_health, ..Self::default() }
    }

    /// Restores a saved horse. `flee_s > 0` means it was fleeing. A dead horse has no body timer left.
    pub fn from_saved(hp: f32, dead: bool, flee_s: f32, cfg: &DangerConfig) -> Self {
        let mut health = Self { max: cfg.max_health, ..Self::default() };
        if dead {
            health.mood = HorseMood::Dead;
        } else {
            health.hp = hp.clamp(0.0, cfg.max_health);
            if flee_s > 0.0 {
                health.mood = HorseMood::Fleeing;
                health.flee_s = flee_s;
            }
        }
        health
    }

    /// The saved values: (hp, dead, flee_s). A horse that was fleeing with 0 seconds saved loads as calm.
    pub fn to_saved(&self) -> (f32, bool, f32) {
        (self.hp, self.is_dead(), self.flee_s)
    }

    pub fn is_dead(&self) -> bool {
        self.mood == HorseMood::Dead
    }

    pub fn is_fleeing(&self) -> bool {
        self.mood == HorseMood::Fleeing
    }

    /// Health as 0.0..=1.0 (0 when max is 0).
    pub fn hp_fraction(&self) -> f32 {
        if self.max > 0.0 { (self.hp / self.max).clamp(0.0, 1.0) } else { 0.0 }
    }

    /// One hit. A dead horse ignores it. A hit to 0 is only `Hit` + `Died` (a dead horse does not flee).
    /// Crossing `badlyHurtBelow` makes it flee, and throws the rider when `ridden`.
    pub fn take_hit(&mut self, dmg: f32, ridden: bool, cfg: &DangerConfig) -> Vec<HorseEvent> {
        if self.is_dead() {
            return Vec::new();
        }
        let was = self.hp;
        self.hp = (self.hp - dmg.max(0.0)).max(0.0);
        self.hurt_clip_cd = cfg.hurt_clip_cooldown_sec;
        let mut events = vec![HorseEvent::Hit];
        if self.hp <= 0.0 {
            self.mood = HorseMood::Dead;
            self.flee_s = 0.0;
            self.body_s = cfg.dead_body_seconds;
            events.push(HorseEvent::Died);
        } else if was > cfg.badly_hurt_below && self.hp <= cfg.badly_hurt_below {
            events.push(HorseEvent::BadlyHurt);
            if ridden {
                events.push(HorseEvent::Thrown);
            }
            self.mood = HorseMood::Fleeing;
            self.flee_s = 0.0;
            events.push(HorseEvent::FleeStart);
        }
        events
    }

    /// Time passes. Counts down the clip cooldown, the flee timer and the body timer.
    /// The flee ends only after `flee_seconds` and when `zombie_within_clear` is false.
    pub fn tick(&mut self, dt: f32, zombie_within_clear: bool, cfg: &DangerConfig) -> Vec<HorseEvent> {
        let mut events = Vec::new();
        self.hurt_clip_cd = (self.hurt_clip_cd - dt).max(0.0);
        match self.mood {
            HorseMood::Fleeing => {
                self.flee_s += dt;
                if self.flee_s >= cfg.flee_seconds && !zombie_within_clear {
                    self.mood = HorseMood::Calm;
                    self.flee_s = 0.0;
                    events.push(HorseEvent::FleeEnd);
                }
            }
            HorseMood::Dead => {
                if self.body_s > 0.0 {
                    self.body_s = (self.body_s - dt).max(0.0);
                    if self.body_s <= 0.0 {
                        events.push(HorseEvent::BodyGone);
                    }
                }
            }
            HorseMood::Calm => {}
        }
        events
    }

    /// Feeding heals a little. Does nothing on a dead horse. Does not stop a flee.
    pub fn heal_feed(&mut self, cfg: &DangerConfig) -> Vec<HorseEvent> {
        self.heal_by(cfg.feed_heal_hp, HorseEvent::FedHeal)
    }

    /// A bandage heals a lot. Does nothing on a dead horse. Does not stop a flee.
    pub fn heal_bandage(&mut self, cfg: &DangerConfig) -> Vec<HorseEvent> {
        self.heal_by(cfg.bandage_heal_hp, HorseEvent::BandageHeal)
    }

    /// Heals a horse standing in its stable, per second of `dt`. Never revives a dead horse.
    pub fn stable_heal_tick(&mut self, cfg: &DangerConfig, dt: f32) {
        if self.is_dead() {
            return;
        }
        self.hp = crate::pens::pen_heal(self.hp, self.max, cfg.stable_heal_per_second, dt);
    }

    fn heal_by(&mut self, amount: f32, event: HorseEvent) -> Vec<HorseEvent> {
        if self.is_dead() {
            return Vec::new();
        }
        self.hp = (self.hp + amount.max(0.0)).min(self.max);
        vec![event]
    }
}
