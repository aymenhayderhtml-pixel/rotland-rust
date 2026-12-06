use std::collections::BTreeMap;

use serde::Deserialize;

use crate::economy::caravan::CaravanConfig;
use crate::economy::day_sim_living::SimLiving;
use crate::economy::supply_demand::{adjusted_price, price_multiplier, stock_after_sale, SupplyDemand};
use crate::economy::town_threat::ThreatConfig;

/// One town in data/day_sim.json.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TownConfig {
    pub name: String,
    pub population: u32,
    /// Food units a day added to the town's food stock.
    pub food_production: u32,
    /// Living-world food at the start and the level caravans aim for (0 when not a caravan town).
    #[serde(default)]
    pub initial_food: u32,
    #[serde(default)]
    pub target_food: u32,
}

/// Shape of data/day_sim.json. All simulator numbers live there.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DaySimConfig {
    pub days: u32,
    pub seed: u64,
    pub player_actions_per_day: u32,
    pub max_units_per_action: u32,
    pub food_id: String,
    pub start_till_dollars: i64,
    pub consume_per_person: f64,
    pub towns: Vec<TownConfig>,
    pub starving_town: TownConfig,
    pub caravans: CaravanConfig,
    pub threat: ThreatConfig,
}

impl DaySimConfig {
    /// Parses and checks the simulator config.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let cfg: Self = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if cfg.max_units_per_action == 0 {
            return Err("maxUnitsPerAction must be at least 1".to_string());
        }
        if !cfg.consume_per_person.is_finite() || cfg.consume_per_person < 0.0 {
            return Err("consumePerPerson must be a finite number, 0 or more".to_string());
        }
        cfg.caravans.validate()?;
        cfg.threat.validate()?;
        Ok(cfg)
    }
}

/// One good the sim trades. Base counts and base prices come from the real config and items.
#[derive(Clone, Debug, PartialEq)]
pub struct SimGood {
    pub id: String,
    pub base_stock: u32,
    /// Price the player pays for one unit at full stock (value x buy rate).
    pub buy_base: i32,
    /// Price the trader pays for one unit at full stock (0 = never bought).
    pub sell_base: i32,
}

/// A town as the sim sees it: its shelves and the money it holds.
#[derive(Clone, Debug, PartialEq)]
pub struct SimTown {
    pub name: String,
    pub population: u32,
    pub food_production: u32,
    pub stock: BTreeMap<String, u32>,
    pub till: i64,
}

impl SimTown {
    /// A town with every good on a full shelf.
    pub fn new(town: &TownConfig, goods: &[SimGood], till: i64) -> Self {
        let stock = goods.iter().map(|g| (g.id.clone(), g.base_stock)).collect();
        Self {
            name: town.name.clone(),
            population: town.population,
            food_production: town.food_production,
            stock,
            till,
        }
    }
}

/// Results of one simulated run. Money is in whole dollars.
#[derive(Clone, Debug, PartialEq)]
pub struct DaySimReport {
    pub days: u32,
    pub player_money_start: i64,
    pub player_money_end: i64,
    pub total_money_start: i64,
    pub total_money_end: i64,
    pub negative_stock: bool,
    pub bad_price: bool,
    pub min_price_seen: i32,
    pub max_price_seen: i32,
    pub price_out_of_bounds: bool,
    pub starved_days: u32,
    pub trades: u32,
    pub food_eaten: u32,
    /// Caravans that left for another town (R95).
    pub caravan_trips: u32,
    /// Towns overrun by threat (R95).
    pub towns_fallen: u32,
}

/// Small seeded generator (splitmix64). No external rand crate.
struct Rng(u64);

impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in 0..n. The caller makes sure n > 0.
    fn below(&mut self, n: u64) -> u64 {
        self.next_u64() % n
    }
}

struct Sim<'a> {
    cfg: &'a DaySimConfig,
    goods: &'a [SimGood],
    supply: &'a SupplyDemand,
    towns: Vec<SimTown>,
    money: i64,
    bag: BTreeMap<String, u32>,
    rng: Rng,
    report: DaySimReport,
    min_price: Option<i32>,
    max_price: Option<i32>,
    living: SimLiving,
}

/// Runs the day sim for `cfg.days` days and returns the report. Pure and deterministic for a seed.
/// Each day: towns restock non-food goods, towns make and eat food, then the player makes random trades.
pub fn run_day_sim(
    seed: u64,
    cfg: &DaySimConfig,
    goods: &[SimGood],
    towns: Vec<SimTown>,
    supply: &SupplyDemand,
    start_money: i64,
) -> DaySimReport {
    let total_start = start_money + towns.iter().map(|t| t.till).sum::<i64>();
    let mut sim = Sim {
        cfg,
        goods,
        supply,
        towns,
        money: start_money,
        bag: BTreeMap::new(),
        rng: Rng(seed),
        report: DaySimReport {
            days: cfg.days,
            player_money_start: start_money,
            player_money_end: start_money,
            total_money_start: total_start,
            total_money_end: total_start,
            negative_stock: false,
            bad_price: false,
            min_price_seen: 0,
            max_price_seen: 0,
            price_out_of_bounds: false,
            starved_days: 0,
            trades: 0,
            food_eaten: 0,
            caravan_trips: 0,
            towns_fallen: 0,
        },
        min_price: None,
        max_price: None,
        living: SimLiving::new(cfg),
    };
    for day in 0..cfg.days {
        sim.restock();
        if sim.feed_towns() {
            sim.report.starved_days += 1;
        }
        sim.living.run_day(day as i32);
        if !sim.towns.is_empty() && !sim.goods.is_empty() {
            for _ in 0..cfg.player_actions_per_day {
                sim.random_trade();
            }
        }
    }
    sim.finish()
}

impl Sim<'_> {
    /// Refills every non-food good to its base count. Food comes only from production.
    fn restock(&mut self) {
        for town in &mut self.towns {
            for good in self.goods {
                if good.id != self.cfg.food_id {
                    town.stock.insert(good.id.clone(), good.base_stock);
                }
            }
        }
    }

    /// Adds food production, then eats. Returns true when any town went short.
    fn feed_towns(&mut self) -> bool {
        let mut short = false;
        for town in &mut self.towns {
            let food = town.stock.entry(self.cfg.food_id.clone()).or_insert(0);
            *food = food.saturating_add(town.food_production);
            let need = (town.population as f64 * self.cfg.consume_per_person).floor() as u32;
            let eaten = need.min(*food);
            *food -= eaten;
            self.report.food_eaten += eaten;
            if eaten < need {
                short = true;
            }
        }
        short
    }

    fn random_trade(&mut self) {
        let town = self.rng.below(self.towns.len() as u64) as usize;
        let good_index = self.rng.below(self.goods.len() as u64) as usize;
        let buying = self.rng.below(2) == 0;
        let units = 1 + self.rng.below(self.cfg.max_units_per_action as u64) as u32;
        let goods = self.goods;
        let good = &goods[good_index];
        let done = if buying {
            self.buy(town, good, units)
        } else {
            self.sell(town, good, units)
        };
        if done > 0 {
            self.report.trades += 1;
        }
    }

    /// The player buys unit by unit; each unit's price follows the shelf. Returns units bought.
    fn buy(&mut self, town: usize, good: &SimGood, units: u32) -> u32 {
        let mut done = 0;
        for _ in 0..units {
            let stock = self.shelf(town, good);
            let price = adjusted_price(good.buy_base, price_multiplier(stock, good.base_stock, self.supply));
            self.note_price(price, good.buy_base);
            if stock == 0 || price <= 0 || self.money < price as i64 {
                break;
            }
            if !self.take_from_shelf(town, good) {
                break;
            }
            self.money -= price as i64;
            self.towns[town].till += price as i64;
            *self.bag.entry(good.id.clone()).or_insert(0) += 1;
            done += 1;
        }
        done
    }

    /// The player sells unit by unit (only items it holds, only goods the trader buys).
    fn sell(&mut self, town: usize, good: &SimGood, units: u32) -> u32 {
        if good.sell_base <= 0 {
            return 0;
        }
        let mut done = 0;
        for _ in 0..units {
            if self.bag.get(&good.id).copied().unwrap_or(0) == 0 {
                break;
            }
            let stock = self.shelf(town, good);
            let price = adjusted_price(good.sell_base, price_multiplier(stock, good.base_stock, self.supply));
            self.note_price(price, good.sell_base);
            if price <= 0 || self.towns[town].till < price as i64 {
                break;
            }
            self.towns[town].till -= price as i64;
            self.money += price as i64;
            if let Some(held) = self.bag.get_mut(&good.id) {
                *held -= 1;
            }
            let new_stock = stock_after_sale(stock, good.base_stock, 1, self.supply);
            self.towns[town].stock.insert(good.id.clone(), new_stock);
            done += 1;
        }
        done
    }

    fn shelf(&self, town: usize, good: &SimGood) -> u32 {
        self.towns[town].stock.get(&good.id).copied().unwrap_or(0)
    }

    /// Takes one unit off a shelf. Never writes a negative count.
    fn take_from_shelf(&mut self, town: usize, good: &SimGood) -> bool {
        let slot = self.towns[town].stock.entry(good.id.clone()).or_insert(0);
        match slot.checked_sub(1) {
            Some(left) => {
                *slot = left;
                true
            }
            None => {
                self.report.negative_stock = true;
                false
            }
        }
    }

    /// Records a price: min and max seen, bad values, and the bounds check.
    fn note_price(&mut self, price: i32, base: i32) {
        if base <= 0 {
            return;
        }
        if price < 1 {
            self.report.bad_price = true;
        }
        self.min_price = Some(self.min_price.map_or(price, |m| m.min(price)));
        self.max_price = Some(self.max_price.map_or(price, |m| m.max(price)));
        let lo = ((base as f32 * self.supply.min_mult).floor() as i32).max(1);
        let hi = ((base as f32 * self.supply.max_mult).ceil() as i32).max(1);
        if price < lo || price > hi {
            self.report.price_out_of_bounds = true;
        }
    }

    fn finish(mut self) -> DaySimReport {
        let till_total: i64 = self.towns.iter().map(|t| t.till).sum();
        self.report.player_money_end = self.money;
        self.report.total_money_end = self.money + till_total;
        self.report.min_price_seen = self.min_price.unwrap_or(0);
        self.report.max_price_seen = self.max_price.unwrap_or(0);
        self.report.caravan_trips = self.living.trips;
        self.report.towns_fallen = self.living.fallen;
        self.report
    }
}
