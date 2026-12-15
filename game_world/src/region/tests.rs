use super::*;

const SAMPLE: &str = r#"{"territories":[
 {"id":"a","name":"A","center":[0,0],"radius":100,"kind":"town","startOwner":"traders","population":40},
 {"id":"b","name":"B","center":[150,0],"radius":100,"kind":"wild","startOwner":"zombies","population":0}],
 "neighbours":[["a","b"]]}"#;

#[test]
fn skeleton_round_trip() {
    let cfg = RegionConfig::from_json(SAMPLE).unwrap();
    let mut s = RegionState::new(&cfg, 7);
    s.tick_day(&cfg);
    let back = RegionState::from_save(&cfg, &s.to_save(), 7);
    assert_eq!(back, s);
    assert_eq!(s.territory_at(&cfg, 140.0, 0.0).unwrap().id, "b");
    assert_eq!(RegionState::from_save(&cfg, &serde_json::Value::Null, 7).day, 0);
}

const CLEAN: &str = r#"{"territories":[
 {"id":"town","name":"Town","center":[0,0],"radius":100,"kind":"town","startOwner":"traders","population":40},
 {"id":"wild","name":"Wild","center":[150,0],"radius":100,"kind":"wild","startOwner":"none","population":0},
 {"id":"dead","name":"Dead","center":[0,150],"radius":100,"kind":"wild","startOwner":"zombies","population":0}],
 "neighbours":[["town","wild"],["town","dead"],["wild","dead"]]}"#;

#[test]
fn deterministic_same_seed() {
    let cfg = RegionConfig::from_json(CLEAN).unwrap();
    let mut one = RegionState::new(&cfg, 42);
    let mut two = RegionState::new(&cfg, 42);
    let mut ev_one = Vec::new();
    let mut ev_two = Vec::new();
    for _ in 0..60 {
        ev_one.push(one.tick_day(&cfg));
        ev_two.push(two.tick_day(&cfg));
    }
    assert_eq!(one, two);
    assert_eq!(ev_one, ev_two);
    assert_eq!(one.day, 60);
}

const MIGRATE: &str = r#"{"territories":[
 {"id":"a","name":"A","center":[0,0],"radius":100,"kind":"town","startOwner":"traders","population":40},
 {"id":"b","name":"B","center":[150,0],"radius":100,"kind":"wild","startOwner":"zombies","population":0}],
 "neighbours":[["a","b"]],
 "hordeMigrateMin":6.0,"hordeMigrateChance":1.0,"hordeMigrateFrac":0.5,
 "threatPerHorde":0.0,"takeoverChance":0.0}"#;

#[test]
fn horde_migration() {
    let cfg = RegionConfig::from_json(MIGRATE).unwrap();
    let mut s = RegionState::new(&cfg, 3);
    s.territories.iter_mut().find(|t| t.id == "b").unwrap().horde = 10.0;
    let events = s.tick_day(&cfg);
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::HordeMoved { from, to, .. } if from == "b" && to == "a"
    )));
    let a = s.get("a").unwrap();
    let b = s.get("b").unwrap();
    assert!(a.horde > 0.0);
    assert!(b.horde < 10.0);
}

const OVERRUN: &str = r#"{"territories":[
 {"id":"a","name":"A","center":[0,0],"radius":100,"kind":"town","startOwner":"traders","population":20},
 {"id":"b","name":"B","center":[150,0],"radius":100,"kind":"wild","startOwner":"zombies","population":0}],
 "neighbours":[["a","b"]],
 "threatPerHorde":0.5,"hordeGrowth":1.0,"hordeMigrateChance":0.0,"takeoverChance":0.0}"#;

#[test]
fn overrun_takes_owner() {
    let cfg = RegionConfig::from_json(OVERRUN).unwrap();
    let mut s = RegionState::new(&cfg, 5);
    s.territories.iter_mut().find(|t| t.id == "b").unwrap().horde = 10.0;
    let events = s.tick_day(&cfg);
    let a = s.get("a").unwrap();
    assert_eq!(a.owner, "zombies");
    assert!(a.threat <= 1.0);
    assert!(events.iter().any(|e| matches!(e, RegionEvent::Overrun { territory } if territory == "a")));
}

const TAKEOVER: &str = r#"{"territories":[
 {"id":"a","name":"A","center":[0,0],"radius":100,"kind":"town","startOwner":"traders","population":40},
 {"id":"b","name":"B","center":[150,0],"radius":100,"kind":"wild","startOwner":"none","population":4}],
 "neighbours":[["a","b"]],
 "takeoverChance":1.0,"takeoverSpareFood":20.0,"takeoverSpareDefence":0.5,
 "threatPerHorde":0.0,"hordeGrowth":0.0}"#;

#[test]
fn faction_takeover() {
    let cfg = RegionConfig::from_json(TAKEOVER).unwrap();
    let mut s = RegionState::new(&cfg, 9);
    s.territories.iter_mut().find(|t| t.id == "a").unwrap().defence = 2.0;
    let events = s.tick_day(&cfg);
    assert_eq!(s.get("b").unwrap().owner, "traders");
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::OwnerChanged { territory, from, to }
            if territory == "b" && from == "none" && to == "traders"
    )));
}

#[test]
fn numbers_stay_sane() {
    let cfg = RegionConfig::from_json(CLEAN).unwrap();
    let mut s = RegionState::new(&cfg, 11);
    for _ in 0..120 {
        s.tick_day(&cfg);
        for t in &s.territories {
            assert!(t.food.is_finite() && t.food >= 0.0, "food {}", t.food);
            assert!(t.defence.is_finite() && t.defence >= 0.0, "defence {}", t.defence);
            assert!(t.horde.is_finite() && t.horde >= 0.0, "horde {}", t.horde);
            assert!(t.threat.is_finite() && (0.0..=1.0).contains(&t.threat), "threat {}", t.threat);
        }
    }
}

#[test]
fn save_round_trip_after_30_days() {
    let cfg = RegionConfig::from_json(CLEAN).unwrap();
    let mut s = RegionState::new(&cfg, 21);
    for _ in 0..30 {
        s.tick_day(&cfg);
    }
    let saved = s.to_save();
    let mut loaded = RegionState::from_save(&cfg, &saved, 21);
    assert_eq!(loaded, s);
    for _ in 0..30 {
        assert_eq!(loaded.tick_day(&cfg), s.tick_day(&cfg));
    }
    assert_eq!(loaded, s);
    assert_eq!(loaded.day, 60);
}

const HOLDINGS: &str = r#"{"territories":[
 {"id":"home","name":"Home","center":[0,0],"radius":100,"kind":"camp","startOwner":"player","population":20},
 {"id":"farm","name":"Farm","center":[150,0],"radius":100,"kind":"farm","startOwner":"player","population":20},
 {"id":"wild","name":"Wild","center":[300,0],"radius":100,"kind":"wild","startOwner":"none","population":0}],
 "neighbours":[["home","farm"],["farm","wild"]],
 "hordeGrowth":0.0,"hordeMigrateChance":0.0,"takeoverChance":0.0,"threatPerHorde":0.0}"#;

#[test]
fn orders_set_focus_and_leader() {
    let cfg = RegionConfig::from_json(HOLDINGS).unwrap();
    let mut s = RegionState::new(&cfg, 1);
    let order = RegionOrder::SetFocus { territory: "home".into(), focus: "food".into() };
    s.apply_order(&cfg, &order).unwrap();
    assert_eq!(s.get("home").unwrap().focus, "food");
    for bad in ["lazy", "FOOD", ""] {
        let order = RegionOrder::SetFocus { territory: "home".into(), focus: bad.into() };
        assert_eq!(s.apply_order(&cfg, &order), Err("unknown focus".into()));
    }
    let order = RegionOrder::SetFocus { territory: "wild".into(), focus: "food".into() };
    assert_eq!(s.apply_order(&cfg, &order), Err("not your holding".into()));
    let order = RegionOrder::SetFocus { territory: "nope".into(), focus: "food".into() };
    assert_eq!(s.apply_order(&cfg, &order), Err("unknown place".into()));

    let order = RegionOrder::SetLeader { territory: "home".into(), survivor: Some("ada".into()) };
    s.apply_order(&cfg, &order).unwrap();
    assert_eq!(s.get("home").unwrap().leader.as_deref(), Some("ada"));
    let order = RegionOrder::SetLeader { territory: "home".into(), survivor: None };
    s.apply_order(&cfg, &order).unwrap();
    assert_eq!(s.get("home").unwrap().leader, None);
    let order = RegionOrder::SetLeader { territory: "wild".into(), survivor: Some("ada".into()) };
    assert_eq!(s.apply_order(&cfg, &order), Err("not your holding".into()));
}

#[test]
fn orders_send_caravan_checks_and_queues() {
    let cfg = RegionConfig::from_json(HOLDINGS).unwrap();
    let mut s = RegionState::new(&cfg, 2);
    let bad = |from: &str, to: &str, food: f32| RegionOrder::SendCaravan {
        from: from.into(),
        to: to.into(),
        food,
    };
    assert_eq!(s.apply_order(&cfg, &bad("home", "home", 5.0)), Err("same holding".into()));
    assert_eq!(s.apply_order(&cfg, &bad("home", "farm", 0.0)), Err("nothing to send".into()));
    assert_eq!(s.apply_order(&cfg, &bad("home", "farm", f32::NAN)), Err("nothing to send".into()));
    assert_eq!(s.apply_order(&cfg, &bad("nope", "farm", 5.0)), Err("unknown place".into()));
    assert_eq!(s.apply_order(&cfg, &bad("home", "nope", 5.0)), Err("unknown place".into()));
    assert_eq!(s.apply_order(&cfg, &bad("wild", "farm", 5.0)), Err("not your holding".into()));
    assert_eq!(s.apply_order(&cfg, &bad("home", "wild", 5.0)), Err("not your holding".into()));
    assert_eq!(s.apply_order(&cfg, &bad("home", "farm", 999.0)), Err("not enough food".into()));
    assert!(s.caravans.is_empty());

    let before = s.get("home").unwrap().food;
    s.apply_order(&cfg, &bad("home", "farm", 10.0)).unwrap();
    assert!((s.get("home").unwrap().food - (before - 10.0)).abs() < 1e-4);
    assert_eq!(s.caravans.len(), 1);
    assert_eq!(s.caravans[0].from, "home");
    assert_eq!(s.caravans[0].to, "farm");
}

#[test]
fn focus_effects_and_leader_bonus() {
    let cfg = RegionConfig::from_json(HOLDINGS).unwrap();
    let tick_with = |focus: &str, leader: Option<&str>| {
        let mut s = RegionState::new(&cfg, 3);
        let order = RegionOrder::SetFocus { territory: "home".into(), focus: focus.into() };
        s.apply_order(&cfg, &order).unwrap();
        if let Some(id) = leader {
            let order = RegionOrder::SetLeader {
                territory: "home".into(),
                survivor: Some(id.into()),
            };
            s.apply_order(&cfg, &order).unwrap();
        }
        s.tick_day(&cfg);
        s
    };
    let bal = tick_with("balanced", None);
    let food = tick_with("food", None);
    let def = tick_with("defence", None);
    let scav = tick_with("scavenge", None);
    assert!(food.get("home").unwrap().food > bal.get("home").unwrap().food);
    assert!(def.get("home").unwrap().defence > bal.get("home").unwrap().defence);
    assert!(scav.player_supplies > bal.player_supplies);
    assert!(bal.player_supplies > 0.0);

    let led = tick_with("food", Some("ada"));
    let diff = led.get("home").unwrap().food - food.get("home").unwrap().food;
    let expected = 20.0 * cfg.focus_food_extra * cfg.leader_focus_bonus;
    assert!((diff - expected).abs() < 1e-4, "leader diff {diff} expected {expected}");
}

#[test]
fn caravan_arrives_next_day() {
    let cfg = RegionConfig::from_json(HOLDINGS).unwrap();
    let mut s = RegionState::new(&cfg, 4);
    let farm_before = s.get("farm").unwrap().food;
    let order = RegionOrder::SendCaravan { from: "home".into(), to: "farm".into(), food: 5.0 };
    s.apply_order(&cfg, &order).unwrap();
    assert!((s.get("farm").unwrap().food - farm_before).abs() < 1e-4);
    s.tick_day(&cfg);
    assert!(s.caravans.is_empty());
    assert!(s.get("farm").unwrap().food >= farm_before + 5.0);
}

#[test]
fn morale_drops_with_no_leader_and_rebels_at_zero() {
    let cfg = RegionConfig::from_json(HOLDINGS).unwrap();
    let mut s = RegionState::new(&cfg, 5);
    {
        let home = s.territories.iter_mut().find(|t| t.id == "home").unwrap();
        home.morale = 1.0;
        home.threat = 0.5;
    }
    let events = s.tick_day(&cfg);
    assert_eq!(s.get("home").unwrap().owner, "none");
    assert_eq!(s.get("home").unwrap().leader, None);
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::Rebelled { territory } if territory == "home"
    )));

    let mut s = RegionState::new(&cfg, 6);
    let order = RegionOrder::SetLeader { territory: "home".into(), survivor: Some("ada".into()) };
    s.apply_order(&cfg, &order).unwrap();
    let with_leader = { s.tick_day(&cfg); s.get("home").unwrap().morale };
    let mut plain = RegionState::new(&cfg, 6);
    plain.tick_day(&cfg);
    assert!(with_leader > plain.get("home").unwrap().morale);
}

#[test]
fn save_round_trip_with_caravans() {
    let cfg = RegionConfig::from_json(HOLDINGS).unwrap();
    let mut s = RegionState::new(&cfg, 7);
    let order = RegionOrder::SendCaravan { from: "home".into(), to: "farm".into(), food: 4.0 };
    s.apply_order(&cfg, &order).unwrap();
    let saved = s.to_save();
    let mut loaded = RegionState::from_save(&cfg, &saved, 7);
    assert_eq!(loaded, s);
    assert_eq!(loaded.caravans.len(), 1);
    assert_eq!(loaded.tick_day(&cfg), s.tick_day(&cfg));
    assert_eq!(loaded, s);
    assert!(loaded.caravans.is_empty());
}
