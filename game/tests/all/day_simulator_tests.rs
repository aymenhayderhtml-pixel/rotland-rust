use std::time::Instant;

use game::economy::*;
use game::items::ItemRegistry;

/// Numbers in data/day_sim.json are Claude defaults (new: DECISIONS 2026-12-06).
struct Setup {
    cfg: DaySimConfig,
    goods: Vec<SimGood>,
    economy: EconomyConfigData,
}

fn setup() -> Setup {
    let items = ItemRegistry::from_repo().expect("ItemRegistry::from_repo");
    let economy = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");
    let text = std::fs::read_to_string(paths::repo_path("data/day_sim.json")).expect("day_sim.json");
    let cfg = DaySimConfig::from_json(&text).expect("day_sim.json parses");
    let goods = economy
        .stock
        .iter()
        .map(|entry| {
            let def = items.get(&entry.id).expect("stocked item exists");
            SimGood {
                id: entry.id.clone(),
                base_stock: entry.qty,
                buy_base: buy_price(def, economy.buy_rate),
                sell_base: sell_price(def, economy.sell_rate),
            }
        })
        .collect();
    Setup { cfg, goods, economy }
}

fn towns(s: &Setup, towns: &[TownConfig]) -> Vec<SimTown> {
    towns
        .iter()
        .map(|t| SimTown::new(t, &s.goods, s.cfg.start_till_dollars))
        .collect()
}

fn run(s: &Setup, seed: u64) -> DaySimReport {
    let start_money = s.economy.start_dollars as i64;
    run_day_sim(
        seed,
        &s.cfg,
        &s.goods,
        towns(s, &s.cfg.towns),
        &SupplyDemand::default(),
        start_money,
    )
}

#[test]
fn r94_sim_json_loads() {
    let s = setup();
    assert_eq!(s.cfg.days, 30);
    assert_eq!(s.cfg.towns.len(), 3);
    assert_eq!(s.cfg.starving_town.name, "Ghosttown");
    assert_eq!(s.cfg.food_id, "canned_beans");
    assert_eq!(s.cfg.seed, 94);
    assert!(DaySimConfig::from_json("{}").is_err());
}

#[test]
fn r94_sim_30_days_finishes_and_money_is_conserved() {
    let s = setup();
    let report = run(&s, s.cfg.seed);
    assert_eq!(report.days, 30);
    assert_eq!(report.total_money_end, report.total_money_start);
    assert!(report.trades > 0, "some trade happened");
    assert_ne!(report.player_money_end, report.player_money_start);
}

#[test]
fn r94_sim_no_negative_stock_and_no_bad_prices() {
    let s = setup();
    let report = run(&s, s.cfg.seed);
    assert!(!report.negative_stock);
    assert!(!report.bad_price);
    assert!(!report.price_out_of_bounds);
    assert!(report.min_price_seen >= 1, "min price {}", report.min_price_seen);
}

#[test]
fn r94_sim_prices_stay_inside_min_and_max() {
    let s = setup();
    let supply = SupplyDemand::default();
    let highest_base = s
        .goods
        .iter()
        .map(|g| g.buy_base.max(g.sell_base))
        .max()
        .unwrap_or(0);
    let ceiling = (highest_base as f32 * supply.max_mult).ceil() as i32;
    for seed in 1..=10u64 {
        let report = run(&s, seed);
        assert!(!report.price_out_of_bounds, "seed {seed} left the bounds");
        assert!(report.max_price_seen <= ceiling, "seed {seed} max {}", report.max_price_seen);
    }
}

#[test]
fn r94_sim_is_deterministic_for_one_seed() {
    let s = setup();
    assert_eq!(run(&s, 94), run(&s, 94));
}

#[test]
fn r95_day_sim_reports_towns_fallen() {
    let s = setup();
    let report = run(&s, s.cfg.seed);
    assert_eq!(report.total_money_end, report.total_money_start);
    assert!(!report.negative_stock);
    assert!(!report.bad_price);
    assert!(!report.price_out_of_bounds);
    // threat grows 0.01 a day: 30 days reach only 0.3, so no town falls in the default run
    assert_eq!(report.towns_fallen, 0);
}

#[test]
fn r95_sim_caravans_move_food_when_a_town_is_short() {
    let s = setup();
    let mut cfg = s.cfg.clone();
    // Dusthollow makes no food: it eats down below target, and Halden sends a caravan
    cfg.towns[0].food_production = 0;
    let start_money = s.economy.start_dollars as i64;
    let report = run_day_sim(
        cfg.seed,
        &cfg,
        &s.goods,
        towns(&s, &cfg.towns),
        &SupplyDemand::default(),
        start_money,
    );
    assert!(report.caravan_trips > 0, "a short town gets a caravan");
}

#[test]
fn r94_sim_starving_town_does_not_panic() {
    let s = setup();
    let start_money = s.economy.start_dollars as i64;
    let ghost = vec![SimTown::new(&s.cfg.starving_town, &s.goods, s.cfg.start_till_dollars)];
    let report = run_day_sim(
        s.cfg.seed,
        &s.cfg,
        &s.goods,
        ghost,
        &SupplyDemand::default(),
        start_money,
    );
    assert!(report.starved_days >= 25, "starved days {}", report.starved_days);
    assert_eq!(report.total_money_end, report.total_money_start);
    assert!(!report.negative_stock);
}

#[test]
fn r94_sim_runs_fast() {
    let s = setup();
    let started = Instant::now();
    for seed in 1..=20u64 {
        let report = run(&s, seed);
        assert_eq!(report.days, 30);
    }
    assert!(started.elapsed().as_secs_f32() < 5.0, "20 runs took {:?}", started.elapsed());
}
