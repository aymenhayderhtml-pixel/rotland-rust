//! V3 W4: the Rot adapts, live. The rules live in `game::adapt` (numbers in data/rot_adapt.json);
//! this module remembers how the player kills in each territory, picks the variant of each zombie
//! that spawns, and keeps the per-zombie numbers the zombie code reads (resists and keen senses).

use std::collections::{HashMap, HashSet};

use game::adapt::{AdaptConfig, AdaptState, KillMethod, Variant};
use glam::Vec3;

use crate::region_play::RegionPlay;

mod kill;
mod look;
mod spawn;

#[cfg(test)]
mod tests;

pub use kill::kill_method;
pub use look::variant_look;
pub use spawn::spawn_adapted;

/// Share of a territory's spawns a variant needs before the player is told once.
// new: DECISIONS 2026-12-15 (W4 task: toast when a variant first passes ~25% weight)
pub const TAUGHT_WEIGHT: f32 = 0.25;

/// Per-zombie adaptation numbers, copied out of the config once at spawn so the zombie code never
/// touches the data file.
#[derive(Clone, Copy, Debug)]
pub struct AdaptTraits {
    /// Damage taken per `KillMethod` (index = method as usize).
    pub resist: [f32; 5],
    /// Multiplier on the range at which it notices the player (1.0 = normal).
    pub notice_mult: f32,
}

/// Live adaptation state: the rules config, the saved pressure, and the variant of every spawned
/// zombie (zombie ids start fresh each load, so `variants` is never saved).
pub struct RotAdaptPlay {
    pub cfg: Option<AdaptConfig>,
    pub state: AdaptState,
    /// Variant of each living adapted zombie.
    pub variants: HashMap<u64, Variant>,
    /// "<territory>|<variant>" already announced as a toast.
    told: HashSet<String>,
}

impl Default for RotAdaptPlay {
    fn default() -> Self {
        Self {
            cfg: AdaptConfig::from_repo().ok(),
            state: AdaptState::default(),
            variants: HashMap::new(),
            told: HashSet::new(),
        }
    }
}

impl RotAdaptPlay {
    /// The territory id holding `at` ("" = wild / no territory).
    pub fn territory(&self, region: &RegionPlay, at: Vec3) -> String {
        territory_at(region, at)
    }

    /// Spawn weights for `territory` (Normal first). Empty rules => always Normal.
    pub fn weights_for(&self, territory: &str) -> Vec<(Variant, f32)> {
        match self.cfg.as_ref() {
            Some(cfg) => self.state.variant_weights(territory, cfg),
            None => vec![(Variant::Normal, 1.0)],
        }
    }

    /// Picks the variant for one zombie about to spawn at `at`; `roll` is a seeded 0..1.
    pub fn spawn_variant(&self, region: &RegionPlay, at: Vec3, roll: f32) -> Variant {
        let territory = self.territory(region, at);
        let weights = self.weights_for(&territory);
        let mut x = roll.clamp(0.0, 1.0);
        let mut picked = Variant::Normal;
        for (variant, weight) in weights {
            picked = variant;
            if x < weight {
                break;
            }
            x -= weight;
        }
        picked
    }

    /// Remembers which variant a spawned zombie got (Normal zombies are not tracked).
    pub fn note_spawn(&mut self, id: u64, variant: Variant) {
        if variant != Variant::Normal {
            self.variants.insert(id, variant);
        }
    }

    /// The resists and senses of one variant, read from the loaded config.
    pub fn traits(&self, variant: Variant) -> AdaptTraits {
        let mut resist = [1.0; 5];
        let mut notice_mult = 1.0;
        if let Some(cfg) = self.cfg.as_ref() {
            for method in kill::METHODS {
                resist[method as usize] = AdaptState::damage_mult(variant, method, cfg);
            }
            notice_mult = AdaptState::notice_mult(variant, cfg);
        }
        AdaptTraits {
            resist,
            notice_mult,
        }
    }

    /// Forgets a zombie that died or left (its id is never used again).
    pub fn forget(&mut self, id: u64) {
        self.variants.remove(&id);
    }

    /// Counts one player kill in `territory`. Returns the one-time toast when a variant there
    /// first passes `TAUGHT_WEIGHT` of the spawns.
    pub fn record_kill(
        &mut self,
        region: &RegionPlay,
        territory: &str,
        method: KillMethod,
    ) -> Option<String> {
        let cfg = self.cfg.as_ref()?;
        self.state.record_kill(territory, method);
        let weights = self.state.variant_weights(territory, cfg);
        for (variant, weight) in weights {
            if variant == Variant::Normal || weight < TAUGHT_WEIGHT {
                continue;
            }
            let key = format!("{territory}|{variant:?}");
            if self.told.insert(key) {
                let place = place_name(region, territory);
                return Some(format!(
                    "The dead near {place} are learning to resist {}",
                    kill::resist_word(variant)
                ));
            }
        }
        None
    }

    /// Once per game day: the pressure in every territory fades.
    pub fn day_passed(&mut self) {
        if let Some(cfg) = self.cfg.as_ref() {
            self.state.day_passed(cfg);
        }
    }

    /// Save value stored under `ADAPT_SAVE_ID` in `systems.extra`.
    pub fn save_value(&self) -> serde_json::Value {
        self.state.to_save()
    }

    /// Restores the saved pressure (old saves have no key: starts empty). Spawned zombies are gone
    /// after a load; the told toasts are rebuilt so the player is not told twice.
    pub fn restore(&mut self, saved: Option<&serde_json::Value>) {
        let empty = serde_json::Value::Null;
        self.state = AdaptState::from_save(saved.unwrap_or(&empty));
        self.variants.clear();
        self.told.clear();
        if self.cfg.is_some() {
            let territories: Vec<String> = self.state.pressure.keys().cloned().collect();
            for territory in territories {
                for (variant, weight) in self.weights_for(&territory) {
                    if variant != Variant::Normal && weight >= TAUGHT_WEIGHT {
                        self.told.insert(format!("{territory}|{variant:?}"));
                    }
                }
            }
        }
    }
}

/// The territory id holding world point `at` ("" when no region data or no territory there).
pub fn territory_at(region: &RegionPlay, at: Vec3) -> String {
    let Some(cfg) = region.cfg.as_ref() else {
        return String::new();
    };
    region
        .state
        .territory_at(cfg, at.x, at.z)
        .map(|t| t.id.clone())
        .unwrap_or_default()
}

/// The readable place name of a territory ("" = the wilds).
pub fn place_name(region: &RegionPlay, territory: &str) -> String {
    if territory.is_empty() {
        return "the wilds".to_string();
    }
    region
        .cfg
        .as_ref()
        .and_then(|cfg| cfg.territory(territory))
        .map(|d| d.name.clone())
        .unwrap_or_else(|| territory.to_string())
}
