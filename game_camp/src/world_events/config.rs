//! The tuning of the curveball world events, loaded from `data/world_events.json`.

use std::path::Path;

use serde::Deserialize;

fn one() -> f32 {
    1.0
}

fn default_banner_seconds() -> f32 {
    6.0 // data: world_events.json bannerSeconds
}

/// One kind of curveball event: its text and what it changes while it runs.
/// Fields it does not set keep the neutral value (multipliers 1.0, no damage).
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct EventDef {
    /// Short id, also the key in the save.
    pub id: String,
    /// Relative chance to be rolled (0 never, bigger is more often).
    #[serde(default = "one")]
    pub weight: f32,
    /// Name for the banner and the notices.
    pub title: String,
    /// One line on the HUD banner.
    pub hud_text: String,
    /// Longer line for the message queue (the journal line).
    pub journal_text: String,
    /// Acid rain damage per second to an exposed player.
    #[serde(default)]
    pub acid_damage_per_second: f32,
    /// Fuel price multiplier (fuel drought: x3).
    #[serde(default = "one")]
    pub fuel_price_mult: f32,
    /// Fuel loot multiplier (fuel drought: half).
    #[serde(default = "one")]
    pub fuel_loot_mult: f32,
    /// Trader price multiplier (trader boom: -30%).
    #[serde(default = "one")]
    pub trader_price_mult: f32,
    /// Trader restock multiplier (trader boom: more stock).
    #[serde(default = "one")]
    pub trader_stock_mult: f32,
    /// Night zombie speed multiplier.
    #[serde(default = "one")]
    pub zombie_speed_mult: f32,
    /// Night zombie spawn multiplier.
    #[serde(default = "one")]
    pub zombie_spawn_mult: f32,
    /// Extra members added to the nearest mega herd (0 keeps it as it is).
    #[serde(default)]
    pub mega_herd_extra: u32,
}

/// All world-event tuning: the cadence and the event table.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorldEventsConfig {
    #[serde(rename = "_why", default)]
    pub why: Option<String>,
    /// Fewest days between two events.
    pub every_days_min: i32,
    /// Most days between two events.
    pub every_days_max: i32,
    /// Shortest event duration in days.
    pub duration_days_min: i32,
    /// Longest event duration in days.
    pub duration_days_max: i32,
    /// Day the very first event can start.
    pub first_event_day: i32,
    /// How long the HUD banner stays up when an event starts.
    #[serde(default = "default_banner_seconds")]
    pub banner_seconds: f32,
    /// The events that can be rolled.
    pub events: Vec<EventDef>,
}

impl Default for WorldEventsConfig {
    fn default() -> Self {
        Self {
            why: None,
            every_days_min: 3,
            every_days_max: 5,
            duration_days_min: 1,
            duration_days_max: 2,
            first_event_day: 2,
            banner_seconds: default_banner_seconds(),
            events: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub enum WorldEventsLoadError {
    Io(std::io::Error),
    Parse(serde_json::Error),
    Validation(String),
}

impl std::fmt::Display for WorldEventsLoadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "could not read world_events file: {e}"),
            Self::Parse(e) => write!(f, "could not parse world_events file: {e}"),
            Self::Validation(e) => write!(f, "invalid world_events configuration: {e}"),
        }
    }
}

impl std::error::Error for WorldEventsLoadError {}

impl WorldEventsConfig {
    /// Reads data/world_events.json from the repo.
    pub fn from_repo() -> Result<Self, WorldEventsLoadError> {
        Self::load(&paths::repo_path("data/world_events.json"))
    }

    /// Reads a world_events.json file at `path`.
    pub fn load(path: &Path) -> Result<Self, WorldEventsLoadError> {
        let text = std::fs::read_to_string(path).map_err(WorldEventsLoadError::Io)?;
        Self::from_json(&text)
    }

    /// Parses world_events.json text and checks the numbers.
    pub fn from_json(text: &str) -> Result<Self, WorldEventsLoadError> {
        let cfg: Self = serde_json::from_str(text).map_err(WorldEventsLoadError::Parse)?;
        cfg.validate().map_err(WorldEventsLoadError::Validation)?;
        Ok(cfg)
    }

    /// The event with this id, if the table has it.
    pub fn event(&self, id: &str) -> Option<&EventDef> {
        self.events.iter().find(|e| e.id == id)
    }

    fn validate(&self) -> Result<(), String> {
        if self.every_days_min < 1 || self.every_days_max < self.every_days_min {
            return Err("everyDaysMin/everyDaysMax must be >= 1 and ordered".into());
        }
        if self.duration_days_min < 1 || self.duration_days_max < self.duration_days_min {
            return Err("durationDaysMin/durationDaysMax must be >= 1 and ordered".into());
        }
        if self.first_event_day < 1 {
            return Err("firstEventDay must be >= 1".into());
        }
        if self.banner_seconds <= 0.0 {
            return Err("bannerSeconds must be > 0".into());
        }
        if self.events.is_empty() {
            return Err("events must not be empty".into());
        }
        if self.events.iter().all(|e| e.weight <= 0.0) {
            return Err("at least one event needs a positive weight".into());
        }
        for (i, e) in self.events.iter().enumerate() {
            if e.id.trim().is_empty() {
                return Err(format!("event {i} has an empty id"));
            }
            if self.events[..i].iter().any(|o| o.id == e.id) {
                return Err(format!("event id '{}' is used twice", e.id));
            }
            for (name, v) in [
                ("fuelPriceMult", e.fuel_price_mult),
                ("fuelLootMult", e.fuel_loot_mult),
                ("traderPriceMult", e.trader_price_mult),
                ("traderStockMult", e.trader_stock_mult),
                ("zombieSpeedMult", e.zombie_speed_mult),
                ("zombieSpawnMult", e.zombie_spawn_mult),
            ] {
                if !v.is_finite() || v < 0.0 {
                    return Err(format!("event '{}' has a bad {name}", e.id));
                }
            }
            if !e.acid_damage_per_second.is_finite() || e.acid_damage_per_second < 0.0 {
                return Err(format!("event '{}' has a bad acidDamagePerSecond", e.id));
            }
        }
        Ok(())
    }
}
