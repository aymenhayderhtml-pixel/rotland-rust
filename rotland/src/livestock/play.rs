//! The livestock runtime: the penned animals and wire snares, the hour clock, the products waiting
//! to be collected, and the `livestock` save value.

use game::livestock::{LivestockConfig, LivestockRng, PennedAnimal, Snare, can_place_near_bush};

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

    /// Sets a snare by a bush. False if it is too far from a bush or one is already set.
    pub fn place_snare(&mut self, distance_to_bush_m: f32) -> bool {
        let Some(cfg) = self.cfg.as_ref() else {
            return false;
        };
        if !can_place_near_bush(&cfg.snare, distance_to_bush_m) {
            return false;
        }
        match self.snares.iter_mut().find(|s| !s.set) {
            Some(snare) => snare.place(),
            None => {
                let mut snare = Snare::default();
                let ok = snare.place();
                self.snares.push(snare);
                ok
            }
        }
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
        serde_json::json!({ "animals": self.animals, "snares": self.snares })
    }

    /// Restores animals and snares from a save value. Missing parts stay empty.
    pub fn load_from_save(&mut self, value: &serde_json::Value) {
        if let Some(v) = value.get("animals") {
            self.animals = serde_json::from_value(v.clone()).unwrap_or_default();
        }
        if let Some(v) = value.get("snares") {
            self.snares = serde_json::from_value(v.clone()).unwrap_or_default();
        }
    }
}
