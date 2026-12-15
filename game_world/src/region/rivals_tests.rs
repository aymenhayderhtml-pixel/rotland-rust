use super::config::RegionConfig;
use super::rivals::{
    RivalsConfig, apply_diplomacy_with, relation, step_day_with,
};
use super::state::{RegionEvent, RegionState};

fn test_cfg() -> RegionConfig {
    let json = r#"{"territories":[
      {"id":"home","name":"Home","center":[0,0],"radius":100,"kind":"camp","startOwner":"player","population":20},
      {"id":"raider","name":"Raider","center":[150,0],"radius":100,"kind":"wild","startOwner":"scrap_raiders","population":30},
      {"id":"weak","name":"Weak","center":[300,0],"radius":100,"kind":"wild","startOwner":"none","population":2},
      {"id":"iron","name":"Iron","center":[-150,0],"radius":100,"kind":"town","startOwner":"iron_remnant","population":60},
      {"id":"traders","name":"Traders","center":[0,150],"radius":100,"kind":"town","startOwner":"free_traders","population":30},
      {"id":"guild","name":"Guild","center":[0,-150],"radius":100,"kind":"town","startOwner":"railroad_guild","population":30}],
      "neighbours":[["home","raider"],["raider","weak"],["home","iron"],["home","traders"],["home","guild"]]}"#;
    RegionConfig::from_json(json).unwrap()
}

const RCFG: &str = r#"{"truceBreakChance":0.0,"factions":{
 "scrap_raiders":{"goal":"raid","raidChance":0.0,"raidFoodFrac":0.5,"tributeChance":0.0,"tributeFood":20.0,"tributeDays":3,"truceCostFood":5.0,"allowsTrade":false},
 "free_traders":{"goal":"trade","tradeFoodPerDay":2.0,"truceCostFood":5.0,"allowsTrade":true},
 "iron_remnant":{"goal":"expand","attackChance":1.0,"attackPerPop":0.5,"expandMinPop":1000,"tributeChance":0.0,"truceCostFood":5.0,"allowsTrade":false},
 "railroad_guild":{"goal":"hold","tradeFoodPerDay":1.0,"truceCostFood":2.0,"allowsTrade":true}
}}"#;

fn advance(
    s: &mut RegionState,
    cfg: &RegionConfig,
    rcfg: &RivalsConfig,
) -> Vec<RegionEvent> {
    s.day += 1;
    let mut events = Vec::new();
    step_day_with(s, cfg, rcfg, &mut events);
    events
}

#[test]
fn raid_steals_food_from_weakest_holding() {
    let cfg = test_cfg();
    let rcfg = RivalsConfig::from_json(
        r#"{"truceBreakChance":0.0,"factions":{"scrap_raiders":{"goal":"raid","raidChance":1.0,"raidFoodFrac":0.5,"tributeChance":0.0}}}"#,
    )
    .unwrap();
    let mut s = RegionState::new(&cfg, 3);
    let mut events = Vec::new();
    step_day_with(&mut s, &cfg, &rcfg, &mut events);
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::Raided { faction, territory, food_lost }
            if faction == "scrap_raiders" && territory == "home" && (*food_lost - 10.0).abs() < 1e-4
    )));
    assert!((s.get("home").unwrap().food - 10.0).abs() < 1e-4);
    assert!((s.get("raider").unwrap().food - 40.0).abs() < 1e-4);

    // A truce stops raids.
    let mut calm = RegionState::new(&cfg, 3);
    calm.relations.insert("scrap_raiders".into(), "truce".into());
    let mut events = Vec::new();
    step_day_with(&mut calm, &cfg, &rcfg, &mut events);
    assert!(!events.iter().any(|e| matches!(e, RegionEvent::Raided { .. })));
    assert!((calm.get("home").unwrap().food - 20.0).abs() < 1e-4);
}

#[test]
fn trade_pact_gives_both_sides_food() {
    let cfg = test_cfg();
    let rcfg = RivalsConfig::from_json(RCFG).unwrap();
    let mut s = RegionState::new(&cfg, 4);
    s.relations.insert("free_traders".into(), "trade".into());
    let mut events = Vec::new();
    step_day_with(&mut s, &cfg, &rcfg, &mut events);
    assert!((s.get("home").unwrap().food - 22.0).abs() < 1e-4);
    assert!((s.get("traders").unwrap().food - 32.0).abs() < 1e-4);

    // No pact, no food.
    let mut plain = RegionState::new(&cfg, 4);
    let mut events = Vec::new();
    step_day_with(&mut plain, &cfg, &rcfg, &mut events);
    assert!((plain.get("home").unwrap().food - 20.0).abs() < 1e-4);
    assert!((plain.get("traders").unwrap().food - 30.0).abs() < 1e-4);
}

#[test]
fn expand_attacks_player_holding_at_war() {
    let cfg = test_cfg();
    let rcfg = RivalsConfig::from_json(RCFG).unwrap();
    let mut s = RegionState::new(&cfg, 5);
    s.relations.insert("iron_remnant".into(), "war".into());
    s.territories.iter_mut().find(|t| t.id == "home").unwrap().defence = 5.0;
    let mut events = Vec::new();
    step_day_with(&mut s, &cfg, &rcfg, &mut events);
    // 60 * 0.5 = 30 > 5 defence, so the holding flips.
    assert_eq!(s.get("home").unwrap().owner, "iron_remnant");
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::OwnerChanged { territory, from, to }
            if territory == "home" && from == "player" && to == "iron_remnant"
    )));

    // At neutral they leave the player alone.
    let mut peace = RegionState::new(&cfg, 5);
    peace.territories.iter_mut().find(|t| t.id == "home").unwrap().defence = 5.0;
    let mut events = Vec::new();
    step_day_with(&mut peace, &cfg, &rcfg, &mut events);
    assert_eq!(peace.get("home").unwrap().owner, "player");
    assert!(!events.iter().any(|e| matches!(e, RegionEvent::OwnerChanged { .. })));
}

#[test]
fn hold_does_nothing_and_unknown_goal_falls_back() {
    let cfg = test_cfg();
    let rcfg = RivalsConfig::from_json(
        r#"{"truceBreakChance":0.0,"factions":{
          "railroad_guild":{"goal":"hold"},
          "mystery":{"goal":"dance"},
          "missing_things":{"tributeChance":1.0,"tributeFood":5.0}
        }}"#,
    )
    .unwrap();
    assert_eq!(rcfg.goal("railroad_guild"), "hold");
    assert_eq!(rcfg.goal("mystery"), "hold");
    assert_eq!(rcfg.goal("not_listed"), "hold");
    let mut s = RegionState::new(&cfg, 6);
    let mut events = Vec::new();
    step_day_with(&mut s, &cfg, &rcfg, &mut events);
    assert!(events.is_empty(), "unexpected events: {events:?}");
    assert_eq!(s.get("home").unwrap().owner, "player");
}

#[test]
fn diplomacy_war_truce_trade() {
    let cfg = test_cfg();
    let rcfg = RivalsConfig::from_json(RCFG).unwrap();
    let mut s = RegionState::new(&cfg, 7);

    // Trade needs a truce first.
    assert_eq!(
        apply_diplomacy_with(&mut s, &cfg, &rcfg, "free_traders", "trade"),
        Err("need a truce first".into())
    );
    // Only traders/railroad accept trade pacts.
    assert_eq!(
        apply_diplomacy_with(&mut s, &cfg, &rcfg, "scrap_raiders", "trade"),
        Err("not a trading faction".into())
    );
    assert_eq!(
        apply_diplomacy_with(&mut s, &cfg, &rcfg, "nobody", "war"),
        Err("unknown faction".into())
    );
    assert_eq!(
        apply_diplomacy_with(&mut s, &cfg, &rcfg, "free_traders", "dance"),
        Err("unknown action".into())
    );

    // War, then the pending RelationChanged toast arrives on the next tick.
    apply_diplomacy_with(&mut s, &cfg, &rcfg, "scrap_raiders", "war").unwrap();
    assert_eq!(relation(&s, "scrap_raiders"), "war");
    let events = advance(&mut s, &cfg, &rcfg);
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::RelationChanged { faction, relation }
            if faction == "scrap_raiders" && relation == "war"
    )));
    // Recent betrayal/war blocks a bought truce.
    assert_eq!(
        apply_diplomacy_with(&mut s, &cfg, &rcfg, "scrap_raiders", "truce"),
        Err("betrayed too recently".into())
    );

    // Truce costs food.
    let before = s.get("home").unwrap().food;
    apply_diplomacy_with(&mut s, &cfg, &rcfg, "free_traders", "truce").unwrap();
    assert_eq!(relation(&s, "free_traders"), "truce");
    assert!((s.get("home").unwrap().food - (before - 5.0)).abs() < 1e-4);
    assert_eq!(
        apply_diplomacy_with(&mut s, &cfg, &rcfg, "free_traders", "truce"),
        Err("already at peace".into())
    );

    // Trade pact from truce.
    apply_diplomacy_with(&mut s, &cfg, &rcfg, "free_traders", "trade").unwrap();
    assert_eq!(relation(&s, "free_traders"), "trade");
    let home_before = s.get("home").unwrap().food;
    let traders_before = s.get("traders").unwrap().food;
    let events = advance(&mut s, &cfg, &rcfg);
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::RelationChanged { faction, relation }
            if faction == "free_traders" && relation == "trade"
    )));
    assert!((s.get("home").unwrap().food - (home_before + 2.0)).abs() < 1e-4);
    assert!((s.get("traders").unwrap().food - (traders_before + 2.0)).abs() < 1e-4);

    // Not enough food blocks a truce.
    let mut poor = RegionState::new(&cfg, 8);
    poor.territories.iter_mut().find(|t| t.id == "home").unwrap().food = 1.0;
    assert_eq!(
        apply_diplomacy_with(&mut poor, &cfg, &rcfg, "railroad_guild", "truce"),
        Err("not enough food".into())
    );
    assert_eq!(relation(&poor, "railroad_guild"), "neutral");
    // Railroad sells truce.
    poor.territories.iter_mut().find(|t| t.id == "home").unwrap().food = 10.0;
    apply_diplomacy_with(&mut poor, &cfg, &rcfg, "railroad_guild", "truce").unwrap();
    assert_eq!(relation(&poor, "railroad_guild"), "truce");
    assert!((poor.get("home").unwrap().food - 8.0).abs() < 1e-4);
}

#[test]
fn diplomacy_tribute_pays_and_clears_demand() {
    let cfg = test_cfg();
    let rcfg = RivalsConfig::from_json(RCFG).unwrap();
    let mut s = RegionState::new(&cfg, 9);
    assert_eq!(
        apply_diplomacy_with(&mut s, &cfg, &rcfg, "scrap_raiders", "tribute"),
        Err("no tribute demand".into())
    );

    s.tribute_demands.insert("scrap_raiders".into(), 8.0);
    s.tribute_due.insert("scrap_raiders".into(), 10);
    apply_diplomacy_with(&mut s, &cfg, &rcfg, "scrap_raiders", "tribute").unwrap();
    assert!((s.get("home").unwrap().food - 12.0).abs() < 1e-4);
    assert!(!s.tribute_demands.contains_key("scrap_raiders"));
    assert!(!s.tribute_due.contains_key("scrap_raiders"));
    assert_eq!(relation(&s, "scrap_raiders"), "truce");
    let events = advance(&mut s, &cfg, &rcfg);
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::RelationChanged { faction, relation }
            if faction == "scrap_raiders" && relation == "truce"
    )));

    // Cannot pay what you do not have.
    let mut poor = RegionState::new(&cfg, 9);
    poor.territories.iter_mut().find(|t| t.id == "home").unwrap().food = 2.0;
    poor.tribute_demands.insert("scrap_raiders".into(), 8.0);
    assert_eq!(
        apply_diplomacy_with(&mut poor, &cfg, &rcfg, "scrap_raiders", "tribute"),
        Err("not enough food".into())
    );
    assert!((poor.tribute_demands["scrap_raiders"] - 8.0).abs() < 1e-4);
}

#[test]
fn unpaid_tribute_turns_to_war_after_deadline() {
    let cfg = test_cfg();
    let rcfg = RivalsConfig::from_json(
        r#"{"truceBreakChance":0.0,"factions":{"scrap_raiders":{
          "goal":"raid","raidChance":0.0,"tributeChance":1.0,"tributeFood":12.0,"tributeDays":2
        }}}"#,
    )
    .unwrap();
    let mut s = RegionState::new(&cfg, 10);
    let mut events = Vec::new();
    step_day_with(&mut s, &cfg, &rcfg, &mut events);
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::TributeDemand { faction, food }
            if faction == "scrap_raiders" && (*food - 12.0).abs() < 1e-4
    )));
    assert_eq!(relation(&s, "scrap_raiders"), "neutral");

    let events = advance(&mut s, &cfg, &rcfg); // day 1
    assert_eq!(relation(&s, "scrap_raiders"), "neutral");
    assert!(!events.iter().any(|e| matches!(e, RegionEvent::RelationChanged { .. })));

    let events = advance(&mut s, &cfg, &rcfg); // day 2 = deadline
    assert_eq!(relation(&s, "scrap_raiders"), "war");
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::RelationChanged { faction, relation }
            if faction == "scrap_raiders" && relation == "war"
    )));
}

#[test]
fn truce_break_chance_edges() {
    let cfg = test_cfg();
    let never = RivalsConfig::from_json(
        r#"{"truceBreakChance":0.0,"factions":{"railroad_guild":{"goal":"hold"}}}"#,
    )
    .unwrap();
    let mut s = RegionState::new(&cfg, 11);
    s.relations.insert("railroad_guild".into(), "truce".into());
    for _ in 0..20 {
        let events = advance(&mut s, &cfg, &never);
        assert!(!events.iter().any(|e| matches!(e, RegionEvent::RelationChanged { .. })));
    }
    assert_eq!(relation(&s, "railroad_guild"), "truce");

    let always = RivalsConfig::from_json(
        r#"{"truceBreakChance":1.0,"factions":{"railroad_guild":{"goal":"hold"}}}"#,
    )
    .unwrap();
    let mut s = RegionState::new(&cfg, 12);
    s.relations.insert("railroad_guild".into(), "truce".into());
    let events = advance(&mut s, &cfg, &always);
    assert_eq!(relation(&s, "railroad_guild"), "war");
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::RelationChanged { faction, relation }
            if faction == "railroad_guild" && relation == "war"
    )));
    // No longer at truce: nothing more to break.
    let events = advance(&mut s, &cfg, &always);
    assert!(!events.iter().any(|e| matches!(e, RegionEvent::RelationChanged { .. })));
}

#[test]
fn save_round_trip_with_rivals() {
    let cfg = test_cfg();
    let rcfg = RivalsConfig::from_json(RCFG).unwrap();
    let mut s = RegionState::new(&cfg, 13);
    apply_diplomacy_with(&mut s, &cfg, &rcfg, "free_traders", "truce").unwrap();
    apply_diplomacy_with(&mut s, &cfg, &rcfg, "free_traders", "trade").unwrap();
    s.tribute_demands.insert("scrap_raiders".into(), 12.0);
    s.tribute_due.insert("scrap_raiders".into(), s.day + 2);

    let saved = s.to_save();
    let mut loaded = RegionState::from_save(&cfg, &saved, 13);
    assert_eq!(loaded, s);
    assert_eq!(relation(&loaded, "free_traders"), "trade");
    assert_eq!(loaded.tribute_demands.get("scrap_raiders"), Some(&12.0));

    let mut ev_one = Vec::new();
    let mut ev_two = Vec::new();
    s.day += 1;
    loaded.day += 1;
    step_day_with(&mut s, &cfg, &rcfg, &mut ev_one);
    step_day_with(&mut loaded, &cfg, &rcfg, &mut ev_two);
    assert_eq!(ev_one, ev_two);
    assert_eq!(loaded, s);
}

#[test]
fn data_file_has_goals() {
    let rcfg = RivalsConfig::from_repo().unwrap();
    assert_eq!(rcfg.goal("scrap_raiders"), "raid");
    assert_eq!(rcfg.goal("free_traders"), "trade");
    assert_eq!(rcfg.goal("iron_remnant"), "expand");
    assert_eq!(rcfg.goal("railroad_guild"), "hold");
    assert_eq!(rcfg.goal("unknown_faction"), "hold");
    assert!(rcfg.faction("scrap_raiders").unwrap().raid_chance > 0.0);
    assert!(rcfg.faction("iron_remnant").unwrap().attack_chance > 0.0);
    assert!(rcfg.faction("free_traders").unwrap().allows_trade);
    assert!(rcfg.faction("railroad_guild").unwrap().allows_trade);
    assert_eq!(rcfg.goal("the_quiet"), "spread");
    assert!(!rcfg.faction("the_quiet").unwrap().allows_trade);
    assert_eq!(rcfg.faction("the_quiet").unwrap().tribute_chance, 0.0);
}

#[test]
fn spread_raises_horde_next_door_and_lowers_threat() {
    let cfg = test_cfg();
    let rcfg = RivalsConfig::from_json(
        r#"{"truceBreakChance":0.0,"factions":{"the_quiet":{"goal":"spread","spreadChance":1.0,"spreadHorde":2.0,"spreadThreatDrop":0.5}}}"#,
    )
    .unwrap();
    let mut s = RegionState::new(&cfg, 3);
    let weak = s.territories.iter_mut().find(|t| t.id == "weak").unwrap();
    weak.owner = "the_quiet".into();
    weak.threat = 1.0;
    let events = advance(&mut s, &cfg, &rcfg);
    // Only neighbour of "weak" that is not theirs is "raider".
    assert!((s.get("raider").unwrap().horde - 2.0).abs() < 1e-4);
    assert!((s.get("weak").unwrap().threat - 0.5).abs() < 1e-4);
    assert_eq!(s.get("weak").unwrap().owner, "the_quiet");
    assert_eq!(relation(&s, "the_quiet"), "neutral");
    assert!(!events.iter().any(|e| matches!(e, RegionEvent::TributeDemand { .. })));
}

#[test]
fn spread_chance_zero_never_adds_horde_but_threat_still_drops() {
    let cfg = test_cfg();
    let rcfg = RivalsConfig::from_json(
        r#"{"truceBreakChance":0.0,"factions":{"the_quiet":{"goal":"spread","spreadChance":0.0,"spreadHorde":5.0,"spreadThreatDrop":0.25}}}"#,
    )
    .unwrap();
    let mut s = RegionState::new(&cfg, 3);
    let weak = s.territories.iter_mut().find(|t| t.id == "weak").unwrap();
    weak.owner = "the_quiet".into();
    weak.threat = 1.0;
    for _ in 0..20 {
        advance(&mut s, &cfg, &rcfg);
    }
    assert_eq!(s.get("raider").unwrap().horde, 0.0);
    assert_eq!(s.get("weak").unwrap().threat, 0.0);
}

#[test]
fn spread_without_land_does_nothing() {
    let cfg = test_cfg();
    let rcfg = RivalsConfig::from_json(
        r#"{"truceBreakChance":0.0,"factions":{"the_quiet":{"goal":"spread","spreadChance":1.0,"spreadHorde":2.0}}}"#,
    )
    .unwrap();
    let mut s = RegionState::new(&cfg, 3);
    let events = advance(&mut s, &cfg, &rcfg);
    assert!(events.is_empty(), "unexpected events: {events:?}");
    assert!(s.territories.iter().all(|t| t.horde == 0.0));
}
