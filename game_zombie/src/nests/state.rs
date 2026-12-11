//! Nest state: HP, defense waves, daily town pressure, the seen marker and the `nests` save.

use glam::Vec2;
use serde_json::json;

use super::config::NestConfigData;
use super::place::NestSpot;

/// Save key in `systems.extra` for the nest HP/dead/seen map.
pub const NESTS_SAVE_ID: &str = "nests";

/// One nest in the world.
#[derive(Clone, Debug, PartialEq)]
pub struct Nest {
    pub id: String,
    /// Town whose threat this nest raises.
    pub town: String,
    pub position: Vec2,
    pub max_hp: f32,
    pub hp: f32,
    pub destroyed: bool,
    /// The player came close enough, so the map marker is shown.
    pub seen: bool,
    /// HP bands already passed (each new band starts a defense wave).
    pub bands_passed: u32,
    /// Loot waiting for the player after the destruction.
    pub loot: Vec<(String, u32)>,
    /// The destruction reward (threat relief and loot) was handed out.
    pub rewarded: bool,
}

/// What one hit did to a nest.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NestHit {
    /// Defense wave zombies to spawn now.
    pub wave: u32,
    /// This hit destroyed the nest.
    pub destroyed: bool,
}

/// The reward of a destroyed nest, for the game to hand out once.
#[derive(Clone, Debug, PartialEq)]
pub struct NestReward {
    pub id: String,
    pub town: String,
    pub position: Vec2,
    pub loot: Vec<(String, u32)>,
}

/// Every nest and the last day the town pressure was added.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Nests {
    pub list: Vec<Nest>,
    last_pressure_day: Option<u32>,
}

/// How many HP bands `hp` has passed (0 at full HP, `bands` at 0 HP).
fn bands_passed(hp: f32, max_hp: f32, bands: u32) -> u32 {
    if max_hp <= 0.0 || bands == 0 {
        return 0;
    }
    let lost = (1.0 - hp / max_hp).clamp(0.0, 1.0);
    ((lost * bands as f32).floor() as u32).min(bands)
}

/// Even ring offsets for one defense wave (XZ around the nest).
pub fn wave_offsets(count: u32, radius: f32) -> Vec<Vec2> {
    (0..count)
        .map(|i| {
            let a = i as f32 / count.max(1) as f32 * std::f32::consts::TAU;
            Vec2::new(a.cos(), a.sin()) * radius
        })
        .collect()
}

impl Nests {
    /// Fresh nests at the placed spots.
    pub fn new(spots: &[NestSpot], cfg: &NestConfigData) -> Self {
        Self {
            list: spots
                .iter()
                .map(|s| Nest {
                    id: s.id.clone(),
                    town: s.town.clone(),
                    position: s.position,
                    max_hp: cfg.max_hp,
                    hp: cfg.max_hp,
                    destroyed: false,
                    seen: false,
                    bands_passed: 0,
                    loot: Vec::new(),
                    rewarded: false,
                })
                .collect(),
            last_pressure_day: None,
        }
    }

    /// Nests still standing.
    pub fn alive(&self) -> usize {
        self.list.iter().filter(|n| !n.destroyed).count()
    }

    /// Nests still standing in `town` (V10 N6: a town is freed once none are left).
    pub fn alive_in_town(&self, town: &str) -> usize {
        self.list.iter().filter(|n| !n.destroyed && n.town == town).count()
    }

    /// One hit on nest `index`. None when the index is wrong, the nest is dead or the damage is bad.
    pub fn hit(&mut self, index: usize, amount: f32, cfg: &NestConfigData) -> Option<NestHit> {
        if !amount.is_finite() || amount <= 0.0 {
            return None;
        }
        let nest = self.list.get_mut(index)?;
        if nest.destroyed {
            return None;
        }
        nest.hp = (nest.hp - amount).max(0.0);
        let bands = bands_passed(nest.hp, nest.max_hp, cfg.wave_bands);
        // one defense wave per hit that passes at least one HP band
        let wave = if bands > nest.bands_passed { cfg.wave_zombies } else { 0 };
        nest.bands_passed = bands;
        let newly_destroyed = nest.hp <= 0.0;
        if newly_destroyed {
            nest.destroyed = true;
            nest.loot = cfg.loot.iter().map(|l| (l.item.clone(), l.count)).collect();
        }
        Some(NestHit { wave, destroyed: newly_destroyed })
    }

    /// Threat added for each alive nest, once per day (empty on the same day again).
    pub fn daily_pressure(&mut self, day: u32, cfg: &NestConfigData) -> Vec<(String, f64)> {
        if self.last_pressure_day == Some(day) {
            return Vec::new();
        }
        self.last_pressure_day = Some(day);
        self.list
            .iter()
            .filter(|n| !n.destroyed)
            .map(|n| (n.town.clone(), cfg.threat_per_day))
            .collect()
    }

    /// Marks every nest within `markerSeenM` of the player as seen. Returns the newly seen ones.
    pub fn mark_seen(&mut self, player: Vec2, cfg: &NestConfigData) -> Vec<(String, Vec2)> {
        let mut out = Vec::new();
        for nest in &mut self.list {
            if nest.seen || nest.destroyed {
                continue;
            }
            if nest.position.distance(player) <= cfg.marker_seen_m {
                nest.seen = true;
                out.push((nest.id.clone(), nest.position));
            }
        }
        out
    }

    /// Rewards of destroyed nests not handed out yet (each once).
    pub fn take_rewards(&mut self) -> Vec<NestReward> {
        let mut out = Vec::new();
        for nest in &mut self.list {
            if nest.destroyed && !nest.rewarded {
                nest.rewarded = true;
                out.push(NestReward {
                    id: nest.id.clone(),
                    town: nest.town.clone(),
                    position: nest.position,
                    loot: std::mem::take(&mut nest.loot),
                });
            }
        }
        out
    }

    /// The save value stored under [`NESTS_SAVE_ID`].
    pub fn to_save(&self) -> serde_json::Value {
        let nests: Vec<serde_json::Value> = self
            .list
            .iter()
            .map(|n| json!({ "id": n.id, "hp": n.hp, "destroyed": n.destroyed, "seen": n.seen }))
            .collect();
        json!({ "lastPressureDay": self.last_pressure_day, "nests": nests })
    }

    /// Restores HP, dead and seen by nest id. Unknown ids and bad entries are skipped.
    pub fn load_save(&mut self, value: &serde_json::Value, cfg: &NestConfigData) {
        self.last_pressure_day = value
            .get("lastPressureDay")
            .and_then(|v| v.as_u64())
            .map(|d| d as u32);
        let Some(arr) = value.get("nests").and_then(|v| v.as_array()) else {
            return;
        };
        for entry in arr {
            let Some(id) = entry.get("id").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(nest) = self.list.iter_mut().find(|n| n.id == id) else {
                continue;
            };
            if let Some(hp) = entry.get("hp").and_then(|v| v.as_f64()) {
                nest.hp = (hp as f32).clamp(0.0, nest.max_hp);
            }
            let saved_dead = entry.get("destroyed").and_then(|v| v.as_bool()).unwrap_or(false);
            nest.destroyed = saved_dead || nest.hp <= 0.0;
            nest.seen = entry.get("seen").and_then(|v| v.as_bool()).unwrap_or(false);
            nest.bands_passed = bands_passed(nest.hp, nest.max_hp, cfg.wave_bands);
            nest.rewarded = nest.destroyed;
        }
    }
}
