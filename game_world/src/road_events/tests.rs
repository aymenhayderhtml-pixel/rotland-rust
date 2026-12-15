use super::*;

const SAMPLE: &str = r#"{
  "distancePerRollM": 100.0,
  "rollChance": 1.0,
  "spawnAheadM": 30.0,
  "hudSeconds": 5.0,
  "events": [
    {"id": "a", "kind": "message", "title": "A", "text": "a", "weight": 1.0},
    {"id": "b", "kind": "zombies", "title": "B", "text": "b", "weight": 1.0, "zombie": "walker", "count": 4},
    {"id": "c", "kind": "drop_ahead", "title": "C", "text": "c", "weight": 1.0,
     "drops": [{"item": "canned_beans", "min": 1, "max": 3, "chance": 1.0}]}
  ]
}"#;

#[test]
fn sample_config_loads() {
    let cfg = RoadEventsConfig::from_json(SAMPLE).expect("sample loads");
    assert_eq!(cfg.events.len(), 3);
    assert_eq!(cfg.events[1].kind, RoadEventKind::Zombies);
}

#[test]
fn no_roll_before_distance() {
    let cfg = RoadEventsConfig::from_json(SAMPLE).unwrap();
    let mut s = RoadEventsState::new(cfg, 7);
    assert!(s.add_road_distance(50.0).is_empty());
    assert_eq!(s.seen_count(), 0);
}

#[test]
fn each_event_fires_once() {
    let cfg = RoadEventsConfig::from_json(SAMPLE).unwrap();
    let mut s = RoadEventsState::new(cfg, 7);
    let mut ids = Vec::new();
    for _ in 0..10 {
        for h in s.add_road_distance(100.0) {
            ids.push(h.event.id);
        }
    }
    assert_eq!(ids.len(), 3, "three events, each seen once");
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 3);
}

#[test]
fn save_round_trip_keeps_seen() {
    let cfg = RoadEventsConfig::from_json(SAMPLE).unwrap();
    let mut s = RoadEventsState::new(cfg.clone(), 3);
    let _ = s.add_road_distance(100.0);
    let saved = s.to_save();
    let mut back = RoadEventsState::new(cfg, 3);
    back.from_save(&saved).unwrap();
    assert_eq!(back.seen_count(), s.seen_count());
}

#[test]
fn pending_survivors_survive_save_and_load() {
    let cfg = RoadEventsConfig::from_json(SAMPLE).unwrap();
    let mut s = RoadEventsState::new(cfg.clone(), 3);
    s.push_pending(PendingRoadEvent {
        position: glam::Vec3::new(4.0, 1.0, -2.0),
        food: "canned_beans".into(),
        faction: "free_traders".into(),
        rep: 5,
        drops: vec![("bandage".into(), 1)],
    });
    let saved = s.to_save();
    let mut back = RoadEventsState::new(cfg, 3);
    back.from_save(&saved).unwrap();
    assert_eq!(back.pending(), s.pending());
    assert_eq!(back.pending().len(), 1);
}

#[test]
fn an_old_save_without_pending_starts_empty() {
    let cfg = RoadEventsConfig::from_json(SAMPLE).unwrap();
    let mut s = RoadEventsState::new(cfg, 3);
    s.from_save(&serde_json::json!({ "seen": [], "travelled_m": 0.0, "rng": 5 })).unwrap();
    assert!(s.pending().is_empty());
}

#[test]
fn bad_config_is_rejected() {
    let bad = SAMPLE.replace("\"rollChance\": 1.0", "\"rollChance\": 2.0");
    assert!(RoadEventsConfig::from_json(&bad).is_err());
}

#[test]
fn survivor_event_parses() {
    let json = SAMPLE.replace(
        "\"events\": [",
        "\"events\": [\n    {\"id\": \"s\", \"kind\": \"survivor\", \"title\": \"S\", \"text\": \"s\", \
         \"weight\": 1.0, \"food\": \"canned_beans\", \"faction\": \"free_traders\", \"rep\": 5},",
    );
    let cfg = RoadEventsConfig::from_json(&json).unwrap();
    let ev = cfg.events.iter().find(|e| e.id == "s").expect("survivor event");
    assert_eq!(ev.kind, RoadEventKind::Survivor);
    assert_eq!(ev.food, "canned_beans");
    assert_eq!(ev.rep, 5);
}

#[test]
fn survivor_without_food_is_rejected() {
    let json = SAMPLE.replace(
        "\"events\": [",
        "\"events\": [\n    {\"id\": \"s\", \"kind\": \"survivor\", \"title\": \"S\", \"text\": \"s\", \"weight\": 1.0},",
    );
    assert!(RoadEventsConfig::from_json(&json).is_err());
}

#[test]
fn pending_survivor_is_found_and_resolved() {
    let cfg = RoadEventsConfig::from_json(SAMPLE).unwrap();
    let mut s = RoadEventsState::new(cfg, 1);
    s.push_pending(PendingRoadEvent {
        position: glam::Vec3::new(10.0, 0.0, 0.0),
        food: "canned_beans".into(),
        faction: "free_traders".into(),
        rep: 5,
        drops: vec![("bandage".into(), 1)],
    });
    assert!(s.pending_near(glam::Vec3::ZERO, 3.0).is_none());
    let (i, p) = s.pending_near(glam::Vec3::new(8.0, 0.0, 0.0), 3.0).expect("in reach");
    assert_eq!(i, 0);
    assert_eq!(p.food, "canned_beans");
    assert!(s.resolve_pending(0).is_some());
    assert!(s.pending().is_empty());
}
