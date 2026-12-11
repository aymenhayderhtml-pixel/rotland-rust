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
fn bad_config_is_rejected() {
    let bad = SAMPLE.replace("\"rollChance\": 1.0", "\"rollChance\": 2.0");
    assert!(RoadEventsConfig::from_json(&bad).is_err());
}
