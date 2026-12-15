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
