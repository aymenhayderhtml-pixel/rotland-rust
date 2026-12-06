//! R95 living world: caravans, town threat, overrun, the saved world and the closed trader.
//! Numbers come from data/living_world.json and data/town_threat.json (new: DECISIONS 2026-12-06).

use std::sync::Arc;

use game::economy::caravan::{deficit, surplus, trip_units};
use game::economy::town_threat::TownThreat;
use game::economy::*;
use game::items::{Inventory, ItemRegistry};

/// Two towns "a" and "b", both with target 5. The route a -> b carries food when a has a surplus.
fn two_towns(a_food: u32, b_food: u32, travel_days: u32) -> LivingConfig {
    let text = format!(
        r#"{{"traderTown":"b","towns":[
            {{"id":"a","name":"A","initialFood":{a_food},"targetFood":5}},
            {{"id":"b","name":"B","initialFood":{b_food},"targetFood":5}}],
           "caravans":{{"maxUnitsPerTrip":3,"routes":[{{"from":"a","to":"b","travelDays":{travel_days}}}]}}}}"#
    );
    LivingConfig::from_json(&text).expect("test living config parses")
}

fn threat_cfg() -> ThreatConfig {
    ThreatConfig::from_repo().expect("town_threat.json loads")
}

fn saved_world(cfg: &LivingConfig, value: serde_json::Value) -> LivingWorld {
    LivingWorld::from_save_value(&value, cfg, &threat_cfg())
}

#[test]
fn r95_living_json_loads() {
    let cfg = LivingConfig::from_repo().expect("living_world.json loads");
    assert_eq!(cfg.trader_town, "halden");
    assert_eq!(cfg.towns.len(), 3);
    assert_eq!(cfg.caravans.max_units_per_trip, 3);
    assert_eq!(cfg.caravans.routes.len(), 3);
    let food = |id: &str| cfg.town(id).map(|t| (t.initial_food, t.target_food));
    assert_eq!(food("dusthollow"), Some((40, 40)));
    assert_eq!(food("blackwater"), Some((10, 25)), "Blackwater starts short");
    assert_eq!(food("halden"), Some((60, 60)));
}

#[test]
fn r95_town_threat_json_loads() {
    let cfg = threat_cfg();
    assert!((cfg.rise_rate_per_day - 0.01).abs() < 1e-9);
    assert!((cfg.caravan_relief - 0.05).abs() < 1e-9);
    assert!((cfg.overrun_at - 1.0).abs() < 1e-9);
    assert!(cfg.start_threat.abs() < 1e-9);
}

#[test]
fn r95_living_config_rejects_bad_numbers() {
    let bad_town = r#"{"traderTown":"b","towns":[{"id":"a","name":"A","initialFood":1,"targetFood":1}],
        "caravans":{"maxUnitsPerTrip":3,"routes":[{"from":"a","to":"zz","travelDays":1}]}}"#;
    assert!(LivingConfig::from_json(bad_town).is_err());
    let zero_days = r#"{"traderTown":"a","towns":[{"id":"a","name":"A","initialFood":1,"targetFood":1},
        {"id":"b","name":"B","initialFood":1,"targetFood":1}],
        "caravans":{"maxUnitsPerTrip":3,"routes":[{"from":"a","to":"b","travelDays":0}]}}"#;
    assert!(LivingConfig::from_json(zero_days).is_err());
    assert!(ThreatConfig::from_json(r#"{"riseRatePerDay":-0.1,"caravanRelief":0.05,"overrunAt":1.0,"startThreat":0.0}"#).is_err());
    assert!(ThreatConfig::from_json(r#"{"riseRatePerDay":0.01,"caravanRelief":0.05,"overrunAt":1.0,"startThreat":1.0}"#).is_err());
}

#[test]
fn r95_caravan_moves_max_three_units() {
    assert_eq!(trip_units(3, 10, 10), 3);
    assert_eq!(surplus(15, 5), 10);
    assert_eq!(deficit(0, 5), 5);
}

#[test]
fn r95_caravan_moves_only_surplus() {
    assert_eq!(trip_units(3, 2, 10), 2, "surplus of 2 moves 2");
    assert_eq!(trip_units(3, 10, 1), 1, "deficit of 1 takes 1");
    assert_eq!(trip_units(3, 0, 10), 0, "no surplus, no trip");
    assert_eq!(surplus(4, 5), 0);
}

#[test]
fn r95_caravan_skips_overrun_town() {
    let cfg = two_towns(10, 0, 1);
    // source overrun: a has the food but cannot send it
    let mut source_down = saved_world(
        &cfg,
        serde_json::json!({"towns": [
            {"id": "a", "food": 10, "threat": {"level": 1.0, "overrun": true}},
            {"id": "b", "food": 0, "threat": {"level": 0.0, "overrun": false}}]}),
    );
    assert_eq!(source_down.daily_step(0, &cfg, &threat_cfg()).trips_started, 0);
    assert_eq!(source_down.food("a"), 10);
    // destination overrun: no caravan to b
    let mut dest_down = saved_world(
        &cfg,
        serde_json::json!({"towns": [
            {"id": "a", "food": 10, "threat": {"level": 0.0, "overrun": false}},
            {"id": "b", "food": 0, "threat": {"level": 1.0, "overrun": true}}]}),
    );
    assert_eq!(dest_down.daily_step(0, &cfg, &threat_cfg()).trips_started, 0);
    assert!(dest_down.trips().is_empty());
}

#[test]
fn r95_caravan_arrives_after_travel_days() {
    let cfg = two_towns(10, 0, 2);
    let mut world = LivingWorld::new(&cfg, &threat_cfg());
    let report = world.daily_step(0, &cfg, &threat_cfg());
    assert_eq!(report.trips_started, 1);
    assert_eq!(world.food("a"), 7, "food leaves the source when the caravan leaves");
    world.daily_step(1, &cfg, &threat_cfg());
    assert_eq!(world.food("b"), 0, "not there after one day");
    assert_eq!(world.trips().len(), 1);
    world.daily_step(2, &cfg, &threat_cfg());
    assert_eq!(world.food("b"), 3, "lands after two days");
    // the first caravan is gone; the leftover surplus (2) and deficit (2) send a second one at once
    assert_eq!(world.trips().len(), 1);
    assert_eq!(world.trips()[0].units, 2);
    assert_eq!(world.trips()[0].arrives_day, 4);
}

#[test]
fn r95_threat_rises_point_zero_one_a_day() {
    // no surplus anywhere, so no caravan lowers the threat
    let cfg = two_towns(5, 5, 1);
    let mut world = LivingWorld::new(&cfg, &threat_cfg());
    assert!(world.threat_level("b").abs() < 1e-9);
    world.daily_step(0, &cfg, &threat_cfg());
    assert!((world.threat_level("b") - 0.01).abs() < 1e-9);
    world.daily_step(1, &cfg, &threat_cfg());
    assert!((world.threat_level("b") - 0.02).abs() < 1e-9);
}

#[test]
fn r95_caravan_arrival_lowers_threat_by_point_zero_five() {
    let cfg = threat_cfg();
    let mut town = TownThreat { level: 0.5, overrun: false };
    let event = town.caravan_arrives("b", 3, &cfg);
    assert!((town.level - 0.45).abs() < 1e-9);
    assert_eq!(event, ThreatEvent::CaravanArrived { town: "b".into(), units: 3 });
    let mut low = TownThreat { level: 0.02, overrun: false };
    low.caravan_arrives("b", 1, &cfg);
    assert!(low.level.abs() < 1e-9, "relief floors at 0");
}

#[test]
fn r95_threat_reaching_one_overruns_town_once() {
    let cfg = threat_cfg();
    let mut town = TownThreat::start(&cfg);
    let mut falls = 0;
    for _ in 0..150 {
        if town.rise_one_day("b", &cfg) == Some(ThreatEvent::TownFell { town: "b".into() }) {
            falls += 1;
        }
    }
    assert_eq!(falls, 1, "the fall is reported once");
    assert!(town.overrun);
}

#[test]
fn r95_overrun_never_clears() {
    let cfg = threat_cfg();
    let mut town = TownThreat { level: 1.0, overrun: true };
    town.caravan_arrives("b", 3, &cfg);
    assert!(town.overrun);
    assert!((town.level - 1.0).abs() < 1e-9, "relief does nothing to an overrun town");
    assert_eq!(town.rise_one_day("b", &cfg), None);
    assert!(town.overrun);
}

#[test]
fn r95_trader_closed_refuses_buy_and_sell() {
    let items = ItemRegistry::from_repo().expect("ItemRegistry::from_repo");
    let config = EconomyConfigData::from_repo().expect("EconomyConfigData::from_repo");
    let registry = Arc::new(items.clone());
    let mut wallet = Wallet::new(100);
    let mut bag = Inventory::with_capacity_and_registry(24, 40.0, registry);
    let mut stock = TraderStock::new(&config);
    bag.add_with_registry("canned_beans", 2, &items);

    stock.set_closed(true);
    assert!(stock.is_closed());
    assert_eq!(buy(&mut wallet, &mut bag, &mut stock, "canned_beans", 2, config.buy_rate, &items), 0);
    assert_eq!(sell_to_trader(&mut wallet, &mut bag, &mut stock, "canned_beans", 2, config.sell_rate, &items), 0);
    assert_eq!(buy_blocker(&wallet, &bag, &stock, "canned_beans", config.buy_rate, &items), Some(BuyBlocker::Closed));
    assert_eq!(BuyBlocker::Closed.as_str(), "Overrun");
    assert_eq!(bag.count("canned_beans"), 2, "nothing was sold");

    stock.set_closed(false);
    assert_eq!(sell_to_trader(&mut wallet, &mut bag, &mut stock, "canned_beans", 1, config.sell_rate, &items), 1);
}

#[test]
fn r95_living_world_save_round_trip() {
    let cfg = two_towns(10, 0, 2);
    let mut world = LivingWorld::new(&cfg, &threat_cfg());
    world.daily_step(0, &cfg, &threat_cfg());
    world.daily_step(1, &cfg, &threat_cfg());
    assert_eq!(world.trips().len(), 1, "a trip is in flight before saving");
    let restored = LivingWorld::from_save_value(&world.to_save(), &cfg, &threat_cfg());
    assert_eq!(restored, world);
    assert_eq!(restored.food("a"), 7);
    assert!((restored.threat_level("b") - 0.02).abs() < 1e-9);
    assert_eq!(restored.trips().len(), 1);
}

#[test]
fn r95_old_save_without_living_world_loads_defaults() {
    let cfg = LivingConfig::from_repo().expect("living_world.json loads");
    let fresh = LivingWorld::new(&cfg, &threat_cfg());
    for value in [serde_json::json!({}), serde_json::json!({"qty": {}, "restockDay": 3})] {
        let world = LivingWorld::from_save_value(&value, &cfg, &threat_cfg());
        assert_eq!(world, fresh);
        assert_eq!(world.food("halden"), 60);
        assert!(world.threat_level("halden").abs() < 1e-9);
        assert!(!world.is_overrun("halden"));
        assert!(world.trips().is_empty());
    }
}

#[test]
fn r95_daily_step_runs_once_per_day() {
    let cfg = two_towns(10, 0, 1);
    let mut world = LivingWorld::new(&cfg, &threat_cfg());
    let first = world.daily_step(3, &cfg, &threat_cfg());
    assert!(first.trips_started > 0);
    for _ in 0..4 {
        assert_eq!(world.daily_step(3, &cfg, &threat_cfg()), StepReport::default());
    }
    assert!((world.threat_level("b") - 0.01).abs() < 1e-9, "threat grew once, not five times");
    assert_eq!(world.daily_step(2, &cfg, &threat_cfg()), StepReport::default(), "an older day does nothing");
}

#[test]
fn r95_event_lines_name_the_town() {
    let cfg = LivingConfig::from_repo().expect("living_world.json loads");
    let arrived = ThreatEvent::CaravanArrived { town: "blackwater".into(), units: 3 };
    assert_eq!(event_line(&arrived, &cfg), "Caravan brought 3 food to Blackwater");
    let fell = ThreatEvent::TownFell { town: "halden".into() };
    assert_eq!(event_line(&fell, &cfg), "Halden has been overrun");
}

#[test]
fn r95_live_towns_change_food_daily() {
    // No caravans here: each town's food moves by its production minus what it eats, once a day.
    let text = r#"{"traderTown":"a","towns":[
        {"id":"a","name":"A","initialFood":40,"targetFood":40,"foodProduction":6,"foodEaten":4},
        {"id":"b","name":"B","initialFood":10,"targetFood":25,"foodProduction":4,"foodEaten":2}],
        "caravans":{"maxUnitsPerTrip":3,"routes":[]}}"#;
    let cfg = LivingConfig::from_json(text).expect("test living config parses");
    let mut world = LivingWorld::new(&cfg, &threat_cfg());
    world.daily_step(1, &cfg, &threat_cfg());
    assert_eq!(world.food("a"), 42, "day 1: 40 + 6 - 4");
    assert_eq!(world.food("b"), 12, "day 1: 10 + 4 - 2");
    world.daily_step(1, &cfg, &threat_cfg());
    assert_eq!(world.food("a"), 42, "same day again changes nothing");
    world.daily_step(2, &cfg, &threat_cfg());
    assert_eq!(world.food("a"), 44, "day 2 changes it again");
    assert_eq!(world.food("b"), 14, "day 2 changes it again");
}

#[test]
fn r95_live_short_town_gets_a_caravan_in_play() {
    // The shipped data: Blackwater starts short, so Halden and Dusthollow send food on day 1.
    let cfg = LivingConfig::from_repo().expect("living_world.json loads");
    let threat = threat_cfg();
    let mut world = LivingWorld::new(&cfg, &threat);
    let report = world.daily_step(1, &cfg, &threat);
    assert!(report.trips_started > 0, "a short town starts a caravan");
    assert!(!world.trips().is_empty());
    assert!(world.trips().iter().all(|t| t.to == "blackwater"), "the short town is the destination");
}
