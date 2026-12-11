//! The roadside event roll: distance walked, which events were seen, and the seeded picks.

use std::collections::HashSet;

use super::config::{RoadEventDef, RoadEventsConfig};

/// The save key for this runtime (`systems.extra`).
pub const ROAD_EVENTS_SAVE_ID: &str = "road_events";

/// Most rolls one call can fire (guards against a huge distance jump).
const MAX_ROLLS_PER_CALL: u32 = 8;

/// One event that fired, with its drops already rolled.
#[derive(Clone, Debug, PartialEq)]
pub struct RoadEventHit {
    /// The event definition.
    pub event: RoadEventDef,
    /// (item id, count) pairs that dropped.
    pub drops: Vec<(String, u32)>,
}

/// The roadside event state: a tiny seeded RNG, the distance since the last roll and the seen ids.
#[derive(Clone, Debug)]
pub struct RoadEventsState {
    cfg: RoadEventsConfig,
    rng: u64,
    travelled_m: f32,
    seen: HashSet<String>,
}

impl RoadEventsState {
    /// A fresh state for `seed` (same seed, same events).
    pub fn new(cfg: RoadEventsConfig, seed: u64) -> Self {
        Self { cfg, rng: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1, travelled_m: 0.0, seen: HashSet::new() }
    }

    /// The numbers in use.
    pub fn config(&self) -> &RoadEventsConfig {
        &self.cfg
    }

    /// Ids of the events that already fired.
    pub fn seen_count(&self) -> usize {
        self.seen.len()
    }

    /// Adds `metres` of road travelled and returns the events that fired on the way.
    /// The caller passes only distance walked or driven on a road.
    pub fn add_road_distance(&mut self, metres: f32) -> Vec<RoadEventHit> {
        if metres <= 0.0 || !metres.is_finite() {
            return Vec::new();
        }
        self.travelled_m += metres;
        let mut hits = Vec::new();
        let mut rolls = 0;
        while self.travelled_m >= self.cfg.distance_per_roll_m && rolls < MAX_ROLLS_PER_CALL {
            self.travelled_m -= self.cfg.distance_per_roll_m;
            rolls += 1;
            if let Some(hit) = self.roll() {
                hits.push(hit);
            }
        }
        if rolls == MAX_ROLLS_PER_CALL {
            self.travelled_m = self.travelled_m.min(self.cfg.distance_per_roll_m);
        }
        hits
    }

    /// One roll: the chance check, then a weighted pick among the unseen events.
    fn roll(&mut self) -> Option<RoadEventHit> {
        if self.next_f32() >= self.cfg.roll_chance {
            return None;
        }
        let pool: Vec<usize> = self
            .cfg
            .events
            .iter()
            .enumerate()
            .filter(|(_, e)| !self.seen.contains(&e.id) && e.weight > 0.0)
            .map(|(i, _)| i)
            .collect();
        let total: f32 = pool.iter().map(|&i| self.cfg.events[i].weight).sum();
        if pool.is_empty() || total <= 0.0 {
            return None;
        }
        let mut pick = self.next_f32() * total;
        let mut chosen = pool[pool.len() - 1];
        for &i in &pool {
            let w = self.cfg.events[i].weight;
            if pick < w {
                chosen = i;
                break;
            }
            pick -= w;
        }
        let event = self.cfg.events[chosen].clone();
        self.seen.insert(event.id.clone());
        let mut drops = Vec::new();
        for d in &event.drops {
            if self.next_f32() < d.chance {
                let span = d.max - d.min;
                let extra = if span == 0 { 0 } else { (self.next_u64() % (span as u64 + 1)) as u32 };
                drops.push((d.item.clone(), d.min + extra));
            }
        }
        Some(RoadEventHit { event, drops })
    }

    fn next_u64(&mut self) -> u64 {
        // splitmix64 step
        self.rng = self.rng.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.rng;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn next_f32(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// The save value: seen ids, distance and the RNG state.
    pub fn to_save(&self) -> serde_json::Value {
        let mut seen: Vec<&String> = self.seen.iter().collect();
        seen.sort();
        serde_json::json!({ "seen": seen, "travelled_m": self.travelled_m, "rng": self.rng })
    }

    /// Reads a saved value back. Unknown ids are kept so they stay seen.
    pub fn from_save(&mut self, value: &serde_json::Value) -> Result<(), String> {
        let seen = value.get("seen").and_then(|v| v.as_array()).ok_or("road events: no seen list")?;
        self.seen = seen.iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
        self.travelled_m = value.get("travelled_m").and_then(|v| v.as_f64()).unwrap_or(0.0) as f32;
        self.rng = value.get("rng").and_then(|v| v.as_u64()).unwrap_or(self.rng) | 1;
        Ok(())
    }
}
