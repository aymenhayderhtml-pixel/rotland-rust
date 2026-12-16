use super::*;
use super::super::{RegionConfig, RegionEvent, RegionOrder, RegionState};

const MAP: &str = r#"{
 "territories":[
  {"id":"home","name":"Home","center":[0,0],"radius":100,"kind":"camp","startOwner":"player","population":20},
  {"id":"farm","name":"Farm","center":[150,0],"radius":100,"kind":"farm","startOwner":"player","population":10},
  {"id":"wild","name":"Wild","center":[300,0],"radius":100,"kind":"wild","startOwner":"none","population":2},
  {"id":"dead","name":"Dead","center":[0,150],"radius":100,"kind":"wild","startOwner":"zombies","population":0},
  {"id":"foe","name":"Foe","center":[0,-150],"radius":100,"kind":"town","startOwner":"scrap_raiders","population":10},
  {"id":"far","name":"Far","center":[450,150],"radius":100,"kind":"town","startOwner":"free_traders","population":10},
  {"id":"far2","name":"Far2","center":[450,300],"radius":100,"kind":"town","startOwner":"free_traders","population":10}
 ],
 "neighbours":[["home","farm"],["farm","wild"],["home","dead"],["home","foe"],["dead","far"],["wild","far"],["wild","far2"]],
 "hordeGrowth":0.0,"hordeMigrateChance":0.0,"takeoverChance":0.0,
 "threatPerHorde":0.0,"threatFromDefence":0.0,
 "defenceGrowth":0.0,"foodPerWorker":0.0,"foodPerPerson":0.0,
 "moraleFoodSurplus":0.0,"moraleHunger":0.0,"moraleNoLeader":0.0,"moraleLeader":0.0,
 "squads":{"rollSpread":0.0}
}"#;

fn cfg() -> RegionConfig {
    RegionConfig::from_json(MAP).unwrap()
}

#[test]
fn send_rules_checked() {
    let cfg = cfg();
    let mut s = RegionState::new(&cfg, 1);
    let send = |s: &mut RegionState, from: &str, to: &str, size: u32, mission: &str| {
        s.apply_order(
            &cfg,
            &RegionOrder::SendSquad {
                from: from.into(),
                to: to.into(),
                size,
                mission: mission.into(),
            },
        )
    };
    assert_eq!(send(&mut s, "home", "farm", 5, "loot"), Err("unknown mission".into()));
    assert_eq!(send(&mut s, "home", "home", 5, "scout"), Err("same place".into()));
    assert_eq!(send(&mut s, "home", "farm", 0, "scout"), Err("no squad".into()));
    assert_eq!(send(&mut s, "nope", "farm", 5, "scout"), Err("unknown place".into()));
    assert_eq!(send(&mut s, "home", "nope", 5, "scout"), Err("unknown place".into()));
    assert_eq!(send(&mut s, "wild", "farm", 5, "scout"), Err("not your holding".into()));
    assert_eq!(send(&mut s, "home", "farm", 20, "scout"), Err("Only 19 people can go".into()));
    assert_eq!(send(&mut s, "home", "farm", 21, "scout"), Err("Only 19 people can go".into()));
    assert_eq!(send(&mut s, "home", "far2", 5, "scout"), Err("too far".into()));
    assert_eq!(send(&mut s, "home", "farm", 5, "attack"), Err("not an enemy".into()));
    assert_eq!(send(&mut s, "home", "wild", 5, "defend"), Err("not your holding".into()));
    assert!(s.squads.is_empty());
    assert_eq!(s.get("home").unwrap().population, 20);

    send(&mut s, "home", "farm", 5, "scout").unwrap();
    assert_eq!(s.get("home").unwrap().population, 15);
    assert_eq!(s.squads.len(), 1);
    assert_eq!(s.squads[0].size, 5);
    assert_eq!(s.squads[0].mission, "scout");
    assert_eq!(s.squads[0].phase, SquadPhase::Travel);
    assert_eq!(s.squads[0].days_left, 1);

    let mut two = RegionState::new(&cfg, 2);
    send(&mut two, "home", "wild", 4, "scout").unwrap();
    assert_eq!(two.squads[0].days_left, 2);
    assert_eq!(two.get("home").unwrap().population, 16);
}

#[test]
fn camp_keeps_one_person_at_home() {
    let cfg = cfg();
    let mut s = RegionState::new(&cfg, 3);
    s.territories.iter_mut().find(|t| t.id == "home").unwrap().population = 6;
    let order = |size: u32| RegionOrder::SendSquad {
        from: "home".into(),
        to: "farm".into(),
        size,
        mission: "scout".into(),
    };
    assert_eq!(s.apply_order(&cfg, &order(6)), Err("Only 5 people can go".into()));
    s.apply_order(&cfg, &order(5)).unwrap();
    assert_eq!(s.get("home").unwrap().population, 1);
    assert_eq!(s.apply_order(&cfg, &order(1)), Err("No one can go: keep 1 at home".into()));
    assert_eq!(s.squads.len(), 1);
}

#[test]
fn captured_empty_holding_keeps_the_survivors() {
    let cfg = cfg();
    let mut s = RegionState::new(&cfg, 7);
    s.territories.iter_mut().find(|t| t.id == "dead").unwrap().horde = 5.0;
    s.apply_order(
        &cfg,
        &RegionOrder::SendSquad {
            from: "home".into(),
            to: "dead".into(),
            size: 10,
            mission: "attack".into(),
        },
    )
    .unwrap();
    s.tick_day(&cfg);
    let dead = s.get("dead").unwrap();
    assert_eq!(dead.owner, "player");
    assert!(dead.population > 0);
    assert_eq!(s.squads[0].size, 0);
    s.tick_day(&cfg);
    assert!(s.squads.is_empty());
    assert_eq!(s.get("home").unwrap().population, 10);
}

#[test]
fn attack_wins_cuts_horde_takes_owner_and_people_return() {
    let cfg = cfg();
    let mut s = RegionState::new(&cfg, 7);
    s.territories.iter_mut().find(|t| t.id == "dead").unwrap().horde = 5.0;
    s.apply_order(
        &cfg,
        &RegionOrder::SendSquad {
            from: "home".into(),
            to: "dead".into(),
            size: 10,
            mission: "attack".into(),
        },
    )
    .unwrap();
    assert_eq!(s.get("home").unwrap().population, 10);

    let day1 = s.tick_day(&cfg);
    let dead = s.get("dead").unwrap();
    assert_eq!(dead.owner, "player");
    assert_eq!(dead.horde, 0.0);
    assert!(day1.iter().any(|e| matches!(
        e,
        RegionEvent::OwnerChanged { territory, from, to }
            if territory == "dead" && from == "zombies" && to == "player"
    )));
    assert_eq!(s.squads.len(), 1);
    assert_eq!(s.squads[0].phase, SquadPhase::Return);
    assert_eq!(s.squads[0].outcome, "won");
    // Captured while empty: the survivors stay there as its people, none walk home.
    let survivors = s.squads[0].size;
    assert_eq!(survivors, 0);
    assert!(s.get("dead").unwrap().population > 0);

    let day2 = s.tick_day(&cfg);
    assert!(s.squads.is_empty());
    assert_eq!(s.get("home").unwrap().population, 10 + survivors);
    assert!(day2.iter().any(|e| matches!(
        e,
        RegionEvent::SquadReturned { to, survivors: n, outcome }
            if to == "dead" && *n == survivors && outcome == "won"
    )));
}

#[test]
fn attack_loses_and_survivors_return() {
    let cfg = cfg();
    let mut s = RegionState::new(&cfg, 8);
    s.territories.iter_mut().find(|t| t.id == "foe").unwrap().defence = 12.0;
    s.apply_order(
        &cfg,
        &RegionOrder::SendSquad {
            from: "home".into(),
            to: "foe".into(),
            size: 10,
            mission: "attack".into(),
        },
    )
    .unwrap();

    s.tick_day(&cfg);
    assert_eq!(s.get("foe").unwrap().owner, "scrap_raiders");
    assert_eq!(s.get("foe").unwrap().defence, 12.0);
    assert_eq!(s.squads.len(), 1);
    assert_eq!(s.squads[0].outcome, "lost");
    let survivors = s.squads[0].size;
    assert_eq!(survivors, 4);

    let events = s.tick_day(&cfg);
    assert!(s.squads.is_empty());
    assert_eq!(s.get("home").unwrap().population, 10 + survivors);
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::SquadReturned { to, survivors: n, outcome }
            if to == "foe" && *n == survivors && outcome == "lost"
    )));
}

#[test]
fn attack_only_flips_faction_territory_when_at_war() {
    let cfg = cfg();
    let mut neutral = RegionState::new(&cfg, 9);
    neutral.territories.iter_mut().find(|t| t.id == "foe").unwrap().defence = 1.0;
    neutral
        .apply_order(
            &cfg,
            &RegionOrder::SendSquad {
                from: "home".into(),
                to: "foe".into(),
                size: 10,
                mission: "attack".into(),
            },
        )
        .unwrap();
    neutral.tick_day(&cfg);
    assert_eq!(neutral.get("foe").unwrap().owner, "scrap_raiders");
    assert_eq!(neutral.squads[0].outcome, "won");

    let mut war = RegionState::new(&cfg, 9);
    war.relations.insert("scrap_raiders".into(), "war".into());
    war.territories.iter_mut().find(|t| t.id == "foe").unwrap().defence = 1.0;
    war.apply_order(
        &cfg,
        &RegionOrder::SendSquad {
            from: "home".into(),
            to: "foe".into(),
            size: 10,
            mission: "attack".into(),
        },
    )
    .unwrap();
    let events = war.tick_day(&cfg);
    assert_eq!(war.get("foe").unwrap().owner, "player");
    assert_eq!(war.squads[0].outcome, "won");
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::OwnerChanged { territory, from, to }
            if territory == "foe" && from == "scrap_raiders" && to == "player"
    )));
}

#[test]
fn defend_adds_defence_for_days_and_returns() {
    let cfg = cfg();
    let mut s = RegionState::new(&cfg, 3);
    s.apply_order(
        &cfg,
        &RegionOrder::SendSquad {
            from: "home".into(),
            to: "farm".into(),
            size: 5,
            mission: "defend".into(),
        },
    )
    .unwrap();
    assert_eq!(s.get("home").unwrap().population, 15);

    s.tick_day(&cfg);
    let bonus = 5.0 * cfg.squads.defend_power_per_unit;
    assert!((s.get("farm").unwrap().defence - bonus).abs() < 1e-4);
    assert_eq!(s.squads.len(), 1);
    assert_eq!(s.squads[0].phase, SquadPhase::Stationed);
    assert_eq!(s.squads[0].outcome, "defended");
    assert_eq!(s.squads[0].days_left, cfg.squads.defend_days);

    let mut returned = None;
    for _ in 0..30 {
        let events = s.tick_day(&cfg);
        if let Some(ev) = events.into_iter().find(|e| matches!(e, RegionEvent::SquadReturned { .. })) {
            returned = Some(ev);
            break;
        }
    }
    assert!(s.squads.is_empty());
    assert_eq!(s.get("home").unwrap().population, 20);
    assert!(matches!(
        returned,
        Some(RegionEvent::SquadReturned { ref to, survivors: 5, ref outcome })
            if to == "farm" && outcome == "defended"
    ));
}

#[test]
fn scout_reveals_target_until_day_and_returns() {
    let cfg = cfg();
    let mut s = RegionState::new(&cfg, 4);
    s.apply_order(
        &cfg,
        &RegionOrder::SendSquad {
            from: "home".into(),
            to: "wild".into(),
            size: 3,
            mission: "scout".into(),
        },
    )
    .unwrap();
    assert_eq!(s.squads[0].days_left, 2);

    s.tick_day(&cfg);
    assert_eq!(s.day, 1);
    assert_eq!(s.squads[0].phase, SquadPhase::Travel);
    assert!(s.scouted_until.is_empty());
    assert!(!is_scouted(&s, "wild"));

    s.tick_day(&cfg);
    assert_eq!(s.day, 2);
    assert_eq!(s.get("wild").unwrap().owner, "none");
    let until = 2 + cfg.squads.scout_reveal_days;
    assert_eq!(s.squads[0].phase, SquadPhase::Return);
    assert_eq!(s.squads[0].outcome, "scouted");
    assert_eq!(s.scouted_until.get("wild"), Some(&until));
    assert!(is_scouted(&s, "wild"));
    assert_eq!(s.squads[0].size, 3);

    s.tick_day(&cfg);
    assert_eq!(s.squads.len(), 1);
    let events = s.tick_day(&cfg);
    assert!(s.squads.is_empty());
    assert_eq!(s.get("home").unwrap().population, 20);
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::SquadReturned { to, survivors: 3, outcome }
            if to == "wild" && outcome == "scouted"
    )));
}

#[test]
fn save_round_trip_with_squad_out() {
    let cfg = cfg();
    let mut s = RegionState::new(&cfg, 5);
    s.apply_order(
        &cfg,
        &RegionOrder::SendSquad {
            from: "home".into(),
            to: "wild".into(),
            size: 5,
            mission: "scout".into(),
        },
    )
    .unwrap();
    s.tick_day(&cfg);
    let saved = s.to_save();
    let mut loaded = RegionState::from_save(&cfg, &saved, 5);
    assert_eq!(loaded, s);
    assert_eq!(loaded.squads.len(), 1);

    assert_eq!(loaded.tick_day(&cfg), s.tick_day(&cfg));
    assert_eq!(loaded, s);
    assert_eq!(loaded.scouted_until.len(), 1);

    let saved_again = s.to_save();
    let loaded_again = RegionState::from_save(&cfg, &saved_again, 5);
    assert_eq!(loaded_again, s);
}
