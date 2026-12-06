//! The caravan and threat part of the 30-day day sim (R95). Each sim town makes and eats food
//! (data/day_sim.json), then caravans and threat run through the same LivingWorld the game uses.

use crate::economy::day_sim::DaySimConfig;
use crate::economy::living_world::{LivingConfig, LivingTown, LivingWorld};
use crate::economy::town_threat::{ThreatConfig, ThreatEvent};

/// Caravan and threat state of one simulated run.
pub struct SimLiving {
    cfg: LivingConfig,
    threat: ThreatConfig,
    world: LivingWorld,
    /// Per sim town: (living town id, food made a day, food eaten a day).
    daily: Vec<(String, i64, i64)>,
    /// Caravans that left during the run.
    pub trips: u32,
    /// Towns that were overrun during the run.
    pub fallen: u32,
}

impl SimLiving {
    /// Builds the living world for the sim's towns. A town's living id is its name in lower case.
    pub fn new(cfg: &DaySimConfig) -> Self {
        let towns = cfg
            .towns
            .iter()
            .map(|t| LivingTown {
                id: t.name.to_lowercase(),
                name: t.name.clone(),
                initial_food: t.initial_food,
                target_food: t.target_food,
                // The sim makes and eats food in run_day, so the living world adds none itself.
                food_production: 0,
                food_eaten: 0,
            })
            .collect();
        let living = LivingConfig {
            trader_town: cfg.towns.first().map(|t| t.name.to_lowercase()).unwrap_or_default(),
            towns,
            caravans: cfg.caravans.clone(),
        };
        let world = LivingWorld::new(&living, &cfg.threat);
        let daily = cfg
            .towns
            .iter()
            .map(|t| {
                let eaten = (f64::from(t.population) * cfg.consume_per_person).floor() as i64;
                (t.name.to_lowercase(), i64::from(t.food_production), eaten)
            })
            .collect();
        Self { cfg: living, threat: cfg.threat.clone(), world, daily, trips: 0, fallen: 0 }
    }

    /// One sim day: towns make and eat food, then caravans and threat run.
    pub fn run_day(&mut self, day: i32) {
        for (id, made, eaten) in &self.daily {
            self.world.change_food(id, made - eaten);
        }
        let report = self.world.daily_step(day, &self.cfg, &self.threat);
        self.trips += report.trips_started;
        self.fallen += report.events.iter().filter(|e| matches!(e, ThreatEvent::TownFell { .. })).count() as u32;
    }
}
