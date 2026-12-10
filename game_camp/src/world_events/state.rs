//! The running curveball event and the small day clock that rolls and ends them.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::config::WorldEventsConfig;
use super::effects::EventEffects;

/// Save key of the world events in `systems.extra`.
pub const WORLD_EVENTS_SAVE_ID: &str = "world_events";

/// One event that is running (or just started).
#[derive(Clone, Debug, PartialEq)]
pub struct ActiveEvent {
    /// The event's id from data/world_events.json.
    pub id: String,
    pub title: String,
    pub hud_text: String,
    pub journal_text: String,
    /// Day it started.
    pub started_day: i32,
    /// Day it ends (the event runs up to the day before this one).
    pub ends_day: i32,
    /// What it changes while it runs.
    pub effects: EventEffects,
}

/// What one day check changed, for the banner and the message line.
#[derive(Clone, Debug, PartialEq)]
pub enum EventChange {
    Started(ActiveEvent),
    Ended(String),
}

/// Saved shape of one running event. Missing keys are defaults.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct ActiveEventSave {
    id: String,
    started_day: i32,
    ends_day: i32,
}

/// Saved shape of the whole state.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase", default)]
struct WorldEventsSave {
    current: Option<ActiveEventSave>,
    next_day: i32,
    last_day: i32,
}

/// The curveball calendar: which event runs, when the next one is due, and the last day seen.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldEventsState {
    config: WorldEventsConfig,
    seed: i32,
    current: Option<ActiveEvent>,
    next_day: i32,
    last_day: i32,
}

impl WorldEventsState {
    /// A fresh calendar: no event yet, the first one due on the config's first day.
    pub fn new(config: WorldEventsConfig, seed: i32) -> Self {
        let next_day = config.first_event_day.max(1);
        Self {
            config,
            seed,
            current: None,
            next_day,
            last_day: 0,
        }
    }

    pub fn config(&self) -> &WorldEventsConfig {
        &self.config
    }

    pub fn seed(&self) -> i32 {
        self.seed
    }

    /// The event running now, if any.
    pub fn current(&self) -> Option<&ActiveEvent> {
        self.current.as_ref()
    }

    /// What the running event changes (neutral when none runs).
    pub fn effects(&self) -> EventEffects {
        self.current.as_ref().map_or_else(EventEffects::none, |e| e.effects)
    }

    /// Weighted, deterministic pick for `day`: the same seed and day always give the same event.
    pub fn roll_index(seed: i32, day: i32, config: &WorldEventsConfig) -> usize {
        if config.events.is_empty() {
            return 0;
        }
        let total: f32 = config.events.iter().map(|e| e.weight.max(0.0)).sum();
        if total <= 0.0 {
            return 0;
        }
        let unit = unit_roll(day_hash(seed, day, 0));
        let mut target = unit * total;
        for (i, e) in config.events.iter().enumerate() {
            let w = e.weight.max(0.0);
            if target < w {
                return i;
            }
            target -= w;
        }
        config.events.len() - 1
    }

    /// How many days until the next event after one ending on `day`.
    fn gap_after(&self, day: i32) -> i32 {
        day_range(
            day_hash(self.seed, day, 1),
            self.config.every_days_min,
            self.config.every_days_max,
        )
    }

    /// How long an event starting on `day` runs (1..=2 days by default).
    fn duration_on(&self, day: i32) -> i32 {
        day_range(
            day_hash(self.seed, day, 2),
            self.config.duration_days_min,
            self.config.duration_days_max,
        )
    }

    /// Once per day: ends an event on its last day and starts the next one when it is due.
    /// Called every frame; only a change of `day` does anything.
    pub fn tick(&mut self, day: i32) -> Vec<EventChange> {
        let mut changes = Vec::new();
        if day <= self.last_day {
            return changes;
        }
        self.last_day = day;
        let ending = self
            .current
            .as_ref()
            .filter(|c| day >= c.ends_day)
            .map(|c| c.title.clone());
        if let Some(title) = ending {
            changes.push(EventChange::Ended(title));
            self.current = None;
            let gap = self.gap_after(day);
            self.next_day = day + gap;
        }
        if self.current.is_none() && day >= self.next_day {
            let idx = Self::roll_index(self.seed, day, &self.config);
            if let Some(def) = self.config.events.get(idx) {
                let event = ActiveEvent {
                    id: def.id.clone(),
                    title: def.title.clone(),
                    hud_text: def.hud_text.clone(),
                    journal_text: def.journal_text.clone(),
                    started_day: day,
                    ends_day: day + self.duration_on(day),
                    effects: EventEffects::of(def),
                };
                self.current = Some(event.clone());
                changes.push(EventChange::Started(event));
            }
        }
        changes
    }

    /// The state as JSON for `systems.extra["world_events"]`.
    pub fn to_save(&self) -> Value {
        let save = WorldEventsSave {
            current: self.current.as_ref().map(|e| ActiveEventSave {
                id: e.id.clone(),
                started_day: e.started_day,
                ends_day: e.ends_day,
            }),
            next_day: self.next_day,
            last_day: self.last_day,
        };
        serde_json::to_value(save).unwrap_or_else(|_| Value::Object(Default::default()))
    }

    /// Restores the state. A damaged value clears the running event and returns Err.
    pub fn from_save(&mut self, value: &Value) -> Result<(), String> {
        match serde_json::from_value::<WorldEventsSave>(value.clone()) {
            Ok(save) => {
                let current = save.current.and_then(|c| self.event_from_save(c));
                self.current = current;
                self.next_day = save.next_day.max(1);
                self.last_day = save.last_day;
                Ok(())
            }
            Err(e) => {
                self.current = None;
                Err(format!("could not read world_events save: {e}"))
            }
        }
    }

    /// One running event from its saved id and days (None when the data no longer has that id).
    fn event_from_save(&self, save: ActiveEventSave) -> Option<ActiveEvent> {
        let def = self.config.event(&save.id)?;
        Some(ActiveEvent {
            id: def.id.clone(),
            title: def.title.clone(),
            hud_text: def.hud_text.clone(),
            journal_text: def.journal_text.clone(),
            started_day: save.started_day,
            ends_day: save.ends_day.max(save.started_day + 1),
            effects: EventEffects::of(def),
        })
    }
}

/// A number in `[min, max]` from a hash (min when max <= min).
fn day_range(h: u64, min: i32, max: i32) -> i32 {
    if max <= min {
        min
    } else {
        min + (h % u64::from((max - min) as u32 + 1)) as i32
    }
}

/// A number in `[0, 1)` from the top bits of a hash.
fn unit_roll(h: u64) -> f32 {
    (h >> 40) as f32 / (1u64 << 24) as f32
}

/// Stable mix of seed, day and a salt (splitmix-style finaliser).
fn day_hash(seed: i32, day: i32, salt: u32) -> u64 {
    let mut h = (seed as u32 as u64) ^ ((day as u32 as u64) << 32) ^ (salt as u64);
    h = h.wrapping_add(0x9E37_79B9_7F4A_7C15);
    h ^= h >> 30;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 27;
    h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config() -> WorldEventsConfig {
        WorldEventsConfig::from_json(
            r#"{
                "everyDaysMin": 2, "everyDaysMax": 2,
                "durationDaysMin": 1, "durationDaysMax": 2,
                "firstEventDay": 2, "bannerSeconds": 5.0,
                "events": [
                    { "id": "acid", "weight": 1, "title": "Acid Rain", "hudText": "h", "journalText": "j",
                      "acidDamagePerSecond": 2.0 },
                    { "id": "fuel", "weight": 1, "title": "Fuel Drought", "hudText": "h", "journalText": "j",
                      "fuelPriceMult": 3.0 },
                    { "id": "boom", "weight": 2, "title": "Trader Boom", "hudText": "h", "journalText": "j",
                      "traderPriceMult": 0.7 }
                ]
            }"#,
        )
        .expect("test config")
    }

    #[test]
    fn event_roll_is_deterministic_and_spreads_over_days() {
        let cfg = config();
        for day in 1..40 {
            let a = WorldEventsState::roll_index(7, day, &cfg);
            let b = WorldEventsState::roll_index(7, day, &cfg);
            assert_eq!(a, b, "same seed and day must pick the same event");
            assert!(a < cfg.events.len());
        }
        let picks: std::collections::BTreeSet<usize> =
            (1..60).map(|d| WorldEventsState::roll_index(7, d, &cfg)).collect();
        assert!(picks.len() >= 2, "the roll should not always pick one event: {picks:?}");
        let seq: Vec<usize> = (1..60).map(|d| WorldEventsState::roll_index(7, d, &cfg)).collect();
        let other: Vec<usize> = (1..60).map(|d| WorldEventsState::roll_index(8, d, &cfg)).collect();
        assert_ne!(seq, other, "a different seed should give a different sequence");
    }

    #[test]
    fn a_zero_weight_event_is_never_rolled() {
        let mut cfg = config();
        cfg.events[0].weight = 0.0;
        cfg.events[1].weight = 0.0;
        for day in 1..200 {
            assert_eq!(WorldEventsState::roll_index(3, day, &cfg), 2, "only the boom has weight");
        }
    }

    #[test]
    fn event_starts_once_and_ends_after_one_or_two_days() {
        let mut state = WorldEventsState::new(config(), 11);
        assert!(state.tick(1).is_empty(), "nothing on day 1 (firstEventDay 2)");
        let started = state.tick(2);
        let ev = match started.as_slice() {
            [EventChange::Started(ev)] => ev.clone(),
            other => panic!("expected one start, got {other:?}"),
        };
        let len = ev.ends_day - ev.started_day;
        assert!((1..=2).contains(&len), "duration must be 1-2 days, got {len}");
        assert!(state.tick(2).is_empty(), "the same day does nothing twice");
        assert!(state.current().is_some());
        let ended = state.tick(ev.ends_day);
        assert_eq!(ended, vec![EventChange::Ended(ev.title.clone())]);
        assert!(state.current().is_none());
        assert_eq!(state.effects(), EventEffects::none(), "no effects after the end");
    }

    #[test]
    fn the_started_event_gives_its_effect_values() {
        let mut state = WorldEventsState::new(config(), 11);
        for day in 1..30 {
            for change in state.tick(day) {
                if let EventChange::Started(ev) = change {
                    let fx = state.effects();
                    assert_eq!(fx, ev.effects);
                    assert_ne!(fx, EventEffects::none(), "a real event changes something");
                    return;
                }
            }
        }
        panic!("an event should start within 30 days");
    }

    #[test]
    fn save_round_trip_keeps_the_running_event() {
        let mut state = WorldEventsState::new(config(), 5);
        for day in 1..10 {
            if !state.tick(day).is_empty() {
                break;
            }
        }
        let running = state.current().cloned().expect("an event is running");
        let saved = state.to_save();
        let mut loaded = WorldEventsState::new(config(), 5);
        loaded.from_save(&saved).expect("save reads back");
        assert_eq!(loaded.current().map(|e| e.id.clone()), Some(running.id));
        assert_eq!(loaded.effects(), running.effects);
        assert!(loaded.tick(running.ends_day).iter().any(|c| matches!(c, EventChange::Ended(_))));
    }
}
