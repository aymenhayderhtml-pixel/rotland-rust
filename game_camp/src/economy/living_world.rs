//! The living world (R95): per-town food, town threat, caravans on the road, and the save format.
//! Numbers come from data/living_world.json (towns and caravans) and data/town_threat.json.

use serde::{Deserialize, Serialize};

use crate::economy::caravan::{deficit, surplus, trip_units, CaravanConfig, CaravanTrip};
use crate::economy::town_threat::{ThreatConfig, ThreatEvent, TownThreat};

/// Save key in the camp's `extra` map (rotland/src/camp/persist.rs).
pub const LIVING_WORLD_SAVE_ID: &str = "livingWorld";

/// "No daily step has run yet". Any real day is greater.
const NO_STEP_DAY: i32 = -1;

/// One town in data/living_world.json.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivingTown {
    pub id: String,
    pub name: String,
    pub initial_food: u32,
    pub target_food: u32,
    /// Food the town makes each day (data/living_world.json foodProduction, copied from day_sim.json).
    #[serde(default)]
    pub food_production: u32,
    /// Food the town eats each day (data/living_world.json foodEaten, copied from day_sim.json).
    #[serde(default)]
    pub food_eaten: u32,
}

/// Shape of data/living_world.json.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LivingConfig {
    /// The town whose trader closes when it is overrun.
    pub trader_town: String,
    pub towns: Vec<LivingTown>,
    pub caravans: CaravanConfig,
}

impl LivingConfig {
    /// Reads data/living_world.json from the repo.
    pub fn from_repo() -> Result<Self, String> {
        let path = paths::repo_path("data/living_world.json");
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Self::from_json(&text)
    }

    /// Parses and checks the living world config.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        cfg.validate()?;
        Ok(cfg)
    }

    /// Checks the caravans, the trader town and every route's towns exist.
    pub fn validate(&self) -> Result<(), String> {
        self.caravans.validate()?;
        if self.town(&self.trader_town).is_none() {
            return Err(format!("traderTown '{}' is not in towns", self.trader_town));
        }
        for route in &self.caravans.routes {
            if self.town(&route.from).is_none() || self.town(&route.to).is_none() {
                return Err(format!("caravan route {} -> {} names an unknown town", route.from, route.to));
            }
        }
        Ok(())
    }

    /// The config entry for a town id.
    pub fn town(&self, id: &str) -> Option<&LivingTown> {
        self.towns.iter().find(|t| t.id == id)
    }
}

/// One town's live state. Its name and target come from LivingConfig.
#[derive(Clone, Debug, PartialEq)]
pub struct LivingTownState {
    pub id: String,
    pub food: u32,
    pub threat: TownThreat,
}

/// What one daily step did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StepReport {
    pub events: Vec<ThreatEvent>,
    pub trips_started: u32,
}

/// The whole living world: towns, caravans on the road and the last day stepped.
#[derive(Clone, Debug, PartialEq)]
pub struct LivingWorld {
    towns: Vec<LivingTownState>,
    trips: Vec<CaravanTrip>,
    last_step_day: i32,
}

impl LivingWorld {
    /// A fresh world: every town at its initial food and the starting threat, no trips.
    pub fn new(cfg: &LivingConfig, threat: &ThreatConfig) -> Self {
        let towns = cfg
            .towns
            .iter()
            .map(|t| LivingTownState { id: t.id.clone(), food: t.initial_food, threat: TownThreat::start(threat) })
            .collect();
        Self { towns, trips: Vec::new(), last_step_day: NO_STEP_DAY }
    }

    fn index_of(&self, id: &str) -> Option<usize> {
        self.towns.iter().position(|t| t.id == id)
    }

    /// Food in a town (0 for an unknown id).
    pub fn food(&self, id: &str) -> u32 {
        self.index_of(id).map_or(0, |i| self.towns[i].food)
    }

    /// Threat level of a town (0 for an unknown id).
    pub fn threat_level(&self, id: &str) -> f64 {
        self.index_of(id).map_or(0.0, |i| self.towns[i].threat.level)
    }

    /// Adds (or removes, negative) threat of a town. V10 W4 Z3: plague nests raise it daily and
    /// destroying one lowers it. Unknown ids and overrun towns do nothing.
    pub fn change_threat(&mut self, id: &str, delta: f64) {
        if let Some(i) = self.index_of(id) {
            self.towns[i].threat.add_threat(delta);
        }
    }

    /// Marks a town overrun (v3 W2 region link): it is overrun and its threat is `level`.
    pub fn overrun_town(&mut self, id: &str, level: f64) {
        if let Some(i) = self.index_of(id) {
            self.towns[i].threat.overrun(level);
        }
    }

    /// Frees an overrun town (V10 N6 reclaim): it is no longer overrun and its threat is `level`.
    pub fn reclaim_town(&mut self, id: &str, level: f64) {
        if let Some(i) = self.index_of(id) {
            self.towns[i].threat.reclaim(level);
        }
    }

    /// True when the town has been overrun (false for an unknown id).
    pub fn is_overrun(&self, id: &str) -> bool {
        self.index_of(id).is_some_and(|i| self.towns[i].threat.overrun)
    }

    /// Caravans on the road.
    pub fn trips(&self) -> &[CaravanTrip] {
        &self.trips
    }

    /// Adds food to a town (negative to take food away), never below 0. Used by the day sim.
    pub fn change_food(&mut self, id: &str, delta: i64) {
        if let Some(i) = self.index_of(id) {
            let next = (i64::from(self.towns[i].food) + delta).max(0);
            self.towns[i].food = u32::try_from(next).unwrap_or(u32::MAX);
        }
    }

    /// Runs the daily step once per day: caravans land, new caravans leave, then threat grows.
    /// A second call on the same day (or an earlier one) does nothing.
    pub fn daily_step(&mut self, day: i32, cfg: &LivingConfig, threat: &ThreatConfig) -> StepReport {
        if day <= self.last_step_day {
            return StepReport::default();
        }
        self.last_step_day = day;
        let mut report = StepReport::default();
        self.make_and_eat(cfg);
        self.land_trips(day, threat, &mut report);
        self.dispatch(day, cfg, &mut report);
        for town in &mut self.towns {
            if let Some(event) = town.threat.rise_one_day(&town.id, threat) {
                report.events.push(event);
            }
        }
        report
    }

    /// Each town makes its food and eats its share for the day (never below 0).
    fn make_and_eat(&mut self, cfg: &LivingConfig) {
        for town in &mut self.towns {
            let Some(town_cfg) = cfg.town(&town.id) else { continue };
            let next = i64::from(town.food) + i64::from(town_cfg.food_production) - i64::from(town_cfg.food_eaten);
            town.food = u32::try_from(next.max(0)).unwrap_or(u32::MAX);
        }
    }

    /// Lands every caravan whose day has come. Its food joins the destination.
    fn land_trips(&mut self, day: i32, threat: &ThreatConfig, report: &mut StepReport) {
        let (arrived, travelling): (Vec<CaravanTrip>, Vec<CaravanTrip>) =
            self.trips.drain(..).partition(|trip| trip.arrives_day <= day);
        self.trips = travelling;
        for trip in arrived {
            let Some(i) = self.index_of(&trip.to) else { continue };
            let town = &mut self.towns[i];
            town.food = town.food.saturating_add(trip.units);
            report.events.push(town.threat.caravan_arrives(&trip.to, trip.units, threat));
        }
    }

    /// Starts one caravan on each free route that has a surplus town and a short town, both not overrun.
    fn dispatch(&mut self, day: i32, cfg: &LivingConfig, report: &mut StepReport) {
        for route in &cfg.caravans.routes {
            if self.trips.iter().any(|t| t.from == route.from && t.to == route.to) {
                continue;
            }
            let (Some(from_i), Some(to_i)) = (self.index_of(&route.from), self.index_of(&route.to)) else {
                continue;
            };
            let (Some(from_cfg), Some(to_cfg)) = (cfg.town(&route.from), cfg.town(&route.to)) else {
                continue;
            };
            if self.towns[from_i].threat.overrun || self.towns[to_i].threat.overrun {
                continue;
            }
            let units = trip_units(
                cfg.caravans.max_units_per_trip,
                surplus(self.towns[from_i].food, from_cfg.target_food),
                deficit(self.towns[to_i].food, to_cfg.target_food),
            );
            if units == 0 {
                continue;
            }
            // units never exceeds the source surplus, so this cannot underflow
            self.towns[from_i].food -= units;
            self.trips.push(CaravanTrip {
                from: route.from.clone(),
                to: route.to.clone(),
                units,
                arrives_day: day.saturating_add(i32::try_from(route.travel_days).unwrap_or(i32::MAX)),
            });
            report.trips_started += 1;
        }
    }

    /// The save value stored under LIVING_WORLD_SAVE_ID.
    pub fn to_save(&self) -> serde_json::Value {
        let saved = SavedWorld {
            towns: self
                .towns
                .iter()
                .map(|t| SavedTown { id: t.id.clone(), food: t.food, threat: t.threat.clone() })
                .collect(),
            trips: self.trips.clone(),
            last_step_day: self.last_step_day,
        };
        serde_json::to_value(saved).unwrap_or(serde_json::Value::Null)
    }

    /// Restores a world from its save value. Anything missing keeps the fresh-world default.
    pub fn from_save_value(value: &serde_json::Value, cfg: &LivingConfig, threat: &ThreatConfig) -> Self {
        let mut world = Self::new(cfg, threat);
        let Ok(saved) = serde_json::from_value::<SavedWorld>(value.clone()) else {
            return world;
        };
        for town in saved.towns {
            if let Some(i) = world.index_of(&town.id) {
                world.towns[i].food = town.food;
                world.towns[i].threat = town.threat;
            }
        }
        world.trips = saved.trips;
        world.last_step_day = saved.last_step_day;
        world
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedTown {
    id: String,
    food: u32,
    threat: TownThreat,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedWorld {
    #[serde(default)]
    towns: Vec<SavedTown>,
    #[serde(default)]
    trips: Vec<CaravanTrip>,
    #[serde(default = "no_step_day")]
    last_step_day: i32,
}

fn no_step_day() -> i32 {
    NO_STEP_DAY
}

/// The one-line message for an event, with town names from the config.
pub fn event_line(event: &ThreatEvent, cfg: &LivingConfig) -> String {
    let name = |id: &str| cfg.town(id).map_or_else(|| id.to_string(), |t| t.name.clone());
    match event {
        ThreatEvent::CaravanArrived { town, units } => format!("Caravan brought {units} food to {}", name(town)),
        ThreatEvent::TownFell { town } => format!("{} has been overrun", name(town)),
    }
}
