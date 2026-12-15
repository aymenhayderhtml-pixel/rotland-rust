//! W4-LORDS unit tests: rise threshold, migration follow, growth/threat bonus, slain cut,
//! unique names and save round trip.

use super::config::RegionConfig;
use super::lords::{HordeLord, LordsConfig, lord_in, slay_with, step_day_with};
use super::state::{RegionEvent, RegionState};

const MAP: &str = r#"{"territories":[
 {"id":"a","name":"A","center":[0,0],"radius":100,"kind":"town","startOwner":"traders","population":10},
 {"id":"b","name":"B","center":[150,0],"radius":100,"kind":"wild","startOwner":"zombies","population":0},
 {"id":"c","name":"C","center":[300,0],"radius":100,"kind":"wild","startOwner":"zombies","population":0}],
 "neighbours":[["a","b"],["b","c"]],
 "hordeGrowth":1.0,"hordeMigrateChance":0.0,"threatPerHorde":0.0,"takeoverChance":0.0}"#;

const LCFG: &str = r#"{"riseHorde":8.0,"growthBonus":0.25,"threatMult":2.0,
 "baseStrength":1.0,"strengthPerHorde":0.5,"maxStrength":3.0,"slainCutFrac":0.4,
 "names":["Alpha","Beta","Gamma"]}"#;

fn map() -> RegionConfig {
    RegionConfig::from_json(MAP).unwrap()
}

fn lcfg() -> LordsConfig {
    LordsConfig::from_json(LCFG).unwrap()
}

fn set_horde(s: &mut RegionState, id: &str, horde: f32) {
    let t = s.territories.iter_mut().find(|t| t.id == id).unwrap();
    t.horde = horde;
}

#[test]
fn lord_rises_at_threshold_with_strength() {
    let cfg = map();
    let lc = lcfg();
    let mut s = RegionState::new(&cfg, 1);

    set_horde(&mut s, "b", 7.5);
    let mut events = Vec::new();
    step_day_with(&mut s, &cfg, &lc, &mut events);
    assert!(s.lords.is_empty(), "below the rise threshold no lord rises");
    assert!(!events.iter().any(|e| matches!(e, RegionEvent::LordRose { .. })));

    set_horde(&mut s, "b", 8.0);
    events.clear();
    step_day_with(&mut s, &cfg, &lc, &mut events);
    assert_eq!(s.lords.len(), 1);
    assert_eq!(s.lords[0].name, "Alpha");
    assert_eq!(s.lords[0].territory, "b");
    assert!(events.iter().any(|e| matches!(
        e,
        RegionEvent::LordRose { name, territory } if name == "Alpha" && territory == "b"
    )));

    // A second day with the same lord does not raise another one there.
    set_horde(&mut s, "b", 10.0);
    events.clear();
    step_day_with(&mut s, &cfg, &lc, &mut events);
    assert_eq!(s.lords.len(), 1);
    assert!(!events.iter().any(|e| matches!(e, RegionEvent::LordRose { .. })));
}

#[test]
fn lord_follows_its_migrating_horde() {
    let cfg = map();
    let lc = LordsConfig { rise_horde: 100.0, ..lcfg() };
    let mut s = RegionState::new(&cfg, 2);
    s.lords.push(HordeLord { name: "Alpha".into(), territory: "b".into(), strength: 1.0 });
    set_horde(&mut s, "b", 5.0);
    set_horde(&mut s, "a", 5.0);
    let mut events = vec![RegionEvent::HordeMoved {
        from: "b".into(),
        to: "a".into(),
        size: 5.0,
    }];
    step_day_with(&mut s, &cfg, &lc, &mut events);
    assert_eq!(s.lords.len(), 1);
    assert_eq!(s.lords[0].territory, "a", "the lord moves with HordeMoved from -> to");
    assert!(lord_in(&s, "a").is_some());
    assert!(lord_in(&s, "b").is_none());
}

#[test]
fn lord_horde_grows_faster_and_pushes_more_threat() {
    let cfg = RegionConfig::from_json(
        r#"{"territories":[
         {"id":"a","name":"A","center":[0,0],"radius":100,"kind":"town","startOwner":"traders","population":10},
         {"id":"b","name":"B","center":[150,0],"radius":100,"kind":"wild","startOwner":"zombies","population":0},
         {"id":"c","name":"C","center":[300,0],"radius":100,"kind":"wild","startOwner":"zombies","population":0}],
         "neighbours":[["a","b"],["b","c"]],
         "hordeGrowth":1.0,"hordeMigrateChance":0.0,"threatPerHorde":0.1,"takeoverChance":0.0}"#,
    )
    .unwrap();
    let lc = LordsConfig { rise_horde: 100.0, ..lcfg() };
    let mut s = RegionState::new(&cfg, 3);
    s.lords.push(HordeLord { name: "Alpha".into(), territory: "b".into(), strength: 1.0 });
    set_horde(&mut s, "b", 4.0);
    set_horde(&mut s, "c", 4.0);
    let mut events = Vec::new();
    step_day_with(&mut s, &cfg, &lc, &mut events);
    let b = s.get("b").unwrap().horde;
    let c = s.get("c").unwrap().horde;
    assert!((b - (4.0 + 1.0 * lc.growth_bonus)).abs() < 1e-4, "lord horde grew faster: {b}");
    assert!((c - 4.0).abs() < 1e-4, "plain horde did not get the bonus: {c}");

    // Threat on a (next door to the lord horde) gets the extra push: 4.25 * 0.1 * (2 - 1) = 0.425.
    let a = s.get("a").unwrap();
    assert!((a.threat - 0.425).abs() < 1e-3, "threat {}", a.threat);
    assert_eq!(a.owner, "traders");
}

#[test]
fn slain_cuts_horde_and_emits_event() {
    let cfg = map();
    let lc = lcfg();
    let mut s = RegionState::new(&cfg, 4);
    s.lords.push(HordeLord { name: "Alpha".into(), territory: "b".into(), strength: 1.5 });
    set_horde(&mut s, "b", 20.0);
    let ev = slay_with(&mut s, &lc, "Alpha").expect("Alpha was there");
    assert!(matches!(
        ev,
        RegionEvent::LordSlain { ref name, ref territory } if name == "Alpha" && territory == "b"
    ));
    assert!(s.lords.is_empty());
    let b = s.get("b").unwrap().horde;
    assert!((b - 12.0).abs() < 1e-4, "slainCutFrac 0.4 leaves 12 of 20, got {b}");
    assert!(slay_with(&mut s, &lc, "Alpha").is_none());
}

#[test]
fn names_stay_unique_when_many_hordes_rise() {
    let cfg = map();
    let lc = LordsConfig { names: vec!["Alpha".into(), "Beta".into()], ..lcfg() };
    let mut s = RegionState::new(&cfg, 5);
    set_horde(&mut s, "b", 9.0);
    set_horde(&mut s, "c", 9.0);
    let mut events = Vec::new();
    step_day_with(&mut s, &cfg, &lc, &mut events);
    assert_eq!(s.lords.len(), 2, "only two names exist");
    assert_ne!(s.lords[0].name, s.lords[1].name);
    assert!(s.lords.iter().all(|l| ["Alpha", "Beta"].contains(&l.name.as_str())));
}

#[test]
fn lords_save_round_trip() {
    let cfg = map();
    let mut s = RegionState::new(&cfg, 6);
    s.lords.push(HordeLord { name: "Alpha".into(), territory: "b".into(), strength: 1.7 });
    let saved = s.to_save();
    let loaded = RegionState::from_save(&cfg, &saved, 6);
    assert_eq!(loaded, s);
    assert_eq!(loaded.lords.len(), 1);
    assert_eq!(loaded.lords[0].name, "Alpha");
    assert_eq!(loaded.lords[0].territory, "b");

    // An old save without lords still loads.
    let mut old = saved.clone();
    old.as_object_mut().unwrap().remove("lords");
    let back = RegionState::from_save(&cfg, &old, 6);
    assert!(back.lords.is_empty());
}

#[test]
fn lords_rise_in_the_sixty_day_sim() {
    let cfg = RegionConfig::from_repo().expect("data/region.json loads");
    for seed in [1u64, 2, 3] {
        let mut s = RegionState::new(&cfg, seed);
        let mut rose = false;
        for _ in 0..60 {
            let events = s.tick_day(&cfg);
            if events.iter().any(|e| matches!(e, RegionEvent::LordRose { .. })) {
                rose = true;
            }
            for l in &s.lords {
                assert!(l.strength.is_finite() && l.strength > 0.0, "seed {seed}: bad strength");
            }
        }
        assert!(rose, "seed {seed}: no Horde Lord rose in 60 days");
    }
}
