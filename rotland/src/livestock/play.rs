//! The livestock runtime: the penned animals and wire snares, the hour clock, the products waiting
//! to be collected, and the `livestock` save value.

use game::livestock::{LivestockConfig, LivestockRng, PennedAnimal, Snare, can_place_near_bush};
use glam::Vec2;

use super::wild::{WildAnimal, spawn_wild, step_wild};

/// Key of the livestock save value.
pub const LIVESTOCK_SAVE_ID: &str = "livestock";

/// Fixed seed for the livestock rolls (the same run gives the same catches).
const SEED: u64 = 0x5EED_0017;

/// Penned animals, wire snares and the products waiting for the player.
#[derive(Default)]
pub struct LivestockPlay {
    cfg: Option<LivestockConfig>,
    rng: Option<LivestockRng>,
    animals: Vec<PennedAnimal>,
    snares: Vec<Snare>,
    /// Game hour of the last step (None until the first step).
    last_hours: Option<f64>,
    /// Products made since the last collect: (item id, count).
    pending_products: Vec<(String, u32)>,
    /// Animals caught by snares since the last collect.
    pending_catches: u32,
    /// Wild animals roaming near the farms (not saved: they respawn on a new load).
    wild: Vec<WildAnimal>,
    wild_spawned: bool,
    /// Where each snare was set (x, z), parallel to `snares`.
    snare_at: Vec<Vec2>,
}

impl LivestockPlay {
    /// Loads the numbers once. A missing or bad file leaves livestock off (logged).
    pub fn ensure_ready(&mut self) {
        if self.cfg.is_some() {
            return;
        }
        match LivestockConfig::from_repo() {
            Ok(cfg) => self.cfg = Some(cfg),
            Err(e) => log::warn!("livestock: {e}; no pen animals or snares"),
        }
        self.rng = Some(LivestockRng::new(SEED));
    }

    /// Game hours since the last call (0 on the first call). Moves the clock mark on.
    pub fn hours_since(&mut self, now_hours: f64) -> f64 {
        let last = self.last_hours.replace(now_hours);
        last.map_or(0.0, |l| (now_hours - l).max(0.0))
    }

    /// Adds a new animal of `species` to the pen. False for an unknown species.
    pub fn add_animal(&mut self, species: &str) -> bool {
        let Some(spec) = self.cfg.as_ref().and_then(|c| c.species(species)) else {
            return false;
        };
        self.animals.push(PennedAnimal::new(spec));
        true
    }

    /// Gives one feed item to the animal at `index`. False if it is not feed for that animal.
    pub fn feed(&mut self, index: usize, item_id: &str) -> bool {
        let Some(cfg) = self.cfg.as_ref() else {
            return false;
        };
        let Some(animal) = self.animals.get_mut(index) else {
            return false;
        };
        let Some(spec) = cfg.species(&animal.species) else {
            return false;
        };
        animal.feed(spec, item_id)
    }

    /// Sets a snare at `pos` (x, z). False if it is too far from a bush or no free snare is left.
    pub fn place_snare(&mut self, pos: Vec2, distance_to_bush_m: f32) -> bool {
        let Some(cfg) = self.cfg.as_ref() else {
            return false;
        };
        if !can_place_near_bush(&cfg.snare, distance_to_bush_m) {
            return false;
        }
        let idx = match self.snares.iter().position(|s| !s.set) {
            Some(i) => i,
            None => {
                self.snares.push(Snare::default());
                self.snare_at.push(pos);
                self.snares.len() - 1
            }
        };
        let ok = self.snares[idx].place();
        if ok {
            self.snare_at[idx] = pos;
        }
        ok
    }

    /// Each snare on the ground: (index, position x/z, holds an animal).
    pub fn snare_spots(&self) -> Vec<(usize, Vec2, bool)> {
        self.snares
            .iter()
            .enumerate()
            .filter(|(_, s)| s.set)
            .map(|(i, s)| (i, self.snare_at.get(i).copied().unwrap_or(Vec2::ZERO), s.caught))
            .collect()
    }

    /// True when `item_id` is feed for the wild animal `species`.
    pub fn wild_takes_feed(&self, species: &str, item_id: &str) -> bool {
        self.cfg
            .as_ref()
            .and_then(|c| c.species(species))
            .is_some_and(|spec| spec.feed_items.iter().any(|i| i == item_id))
    }

    /// Spawns the wild animals once, around `centres` (x, z). False if already spawned or no centres.
    pub fn spawn_wild_once(&mut self, centres: &[Vec2]) -> bool {
        if self.wild_spawned || centres.is_empty() {
            return false;
        }
        let (Some(cfg), Some(rng)) = (self.cfg.as_ref(), self.rng.as_mut()) else {
            return false;
        };
        self.wild = spawn_wild(cfg, centres, rng);
        self.wild_spawned = true;
        true
    }

    /// Moves the wild animals (wander, or follow the player when lured).
    pub fn step_wild(&mut self, dt: f32, player: Vec2) {
        let (Some(cfg), Some(rng)) = (self.cfg.as_ref(), self.rng.as_mut()) else {
            return;
        };
        step_wild(&mut self.wild, cfg, dt, player, rng);
    }

    pub fn wild(&self) -> &[WildAnimal] {
        &self.wild
    }

    pub fn wild_mut(&mut self) -> &mut Vec<WildAnimal> {
        &mut self.wild
    }

    /// The animals kept in the pen.
    pub fn penned(&self) -> &[PennedAnimal] {
        &self.animals
    }

    /// Hop height from the numbers (no bob when the file did not load).
    pub fn hop_height_m(&self) -> f32 {
        self.cfg.as_ref().map_or(0.0, |c| c.wild.hop_height_m)
    }

    /// Hop period from the numbers.
    pub fn hop_period_s(&self) -> f32 {
        self.cfg.as_ref().map_or(1.0, |c| c.wild.hop_period_s)
    }

    /// The item a caught snare gives (from the numbers, raw meat by default).
    pub fn catch_item(&self) -> String {
        self.cfg.as_ref().map_or_else(|| "raw_meat".to_string(), |c| c.snare.catch_item.clone())
    }

    /// Lure distance from the numbers (4 m when the file did not load).
    pub fn lure_range_m(&self) -> f32 {
        self.cfg.as_ref().map_or(4.0, |c| c.wild.lure_range_m)
    }

    /// Takes the animal out of the caught snare at `index`. False if it holds nothing.
    pub fn collect_snare(&mut self, index: usize) -> bool {
        self.snares.get_mut(index).is_some_and(|s| s.collect())
    }

    /// Runs `hours` of game time for the snares and the penned animals.
    pub fn advance_hours(&mut self, hours: f32) {
        let (Some(cfg), Some(rng)) = (self.cfg.as_ref(), self.rng.as_mut()) else {
            return;
        };
        if !hours.is_finite() || hours <= 0.0 {
            return;
        }
        for snare in &mut self.snares {
            if snare.advance(&cfg.snare, hours, rng) {
                self.pending_catches += 1;
            }
        }
        let dt_days = hours / 24.0;
        let mut newborns = Vec::new();
        for animal in &mut self.animals {
            let Some(spec) = cfg.species(&animal.species) else {
                continue;
            };
            let out = animal.advance(spec, dt_days, rng);
            if let Some(item) = spec.product.as_ref().filter(|_| out.products > 0) {
                self.pending_products.push((item.clone(), out.products));
            }
            if out.newborn {
                newborns.push(spec.id.clone());
            }
        }
        self.animals.retain(|a| a.is_alive());
        for id in newborns {
            if let Some(spec) = cfg.species(&id) {
                self.animals.push(PennedAnimal::new(spec));
            }
        }
    }

    /// Takes the products made since the last call.
    pub fn take_products(&mut self) -> Vec<(String, u32)> {
        std::mem::take(&mut self.pending_products)
    }

    /// Takes the number of snare catches since the last call.
    pub fn take_catches(&mut self) -> u32 {
        std::mem::take(&mut self.pending_catches)
    }

    /// The save value stored under [`LIVESTOCK_SAVE_ID`].
    pub fn to_save(&self) -> serde_json::Value {
        let at: Vec<[f32; 2]> = self.snare_at.iter().map(|p| [p.x, p.y]).collect();
        serde_json::json!({ "animals": self.animals, "snares": self.snares, "snareAt": at })
    }

    /// Restores animals and snares from a save value. Missing parts stay empty.
    pub fn load_from_save(&mut self, value: &serde_json::Value) {
        if let Some(v) = value.get("animals") {
            self.animals = serde_json::from_value(v.clone()).unwrap_or_default();
        }
        if let Some(v) = value.get("snares") {
            self.snares = serde_json::from_value(v.clone()).unwrap_or_default();
        }
        if let Some(v) = value.get("snareAt") {
            let at: Vec<[f32; 2]> = serde_json::from_value(v.clone()).unwrap_or_default();
            self.snare_at = at.into_iter().map(|p| Vec2::new(p[0], p[1])).collect();
        }
        self.snare_at.resize(self.snares.len(), Vec2::ZERO);
    }
}
