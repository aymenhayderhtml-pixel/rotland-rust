use super::*;

fn cfg() -> ReclaimConfig {
    ReclaimConfig::from_json(
        r#"{"killsNeeded": 3, "threatAfter": 0.2, "dropEveryDays": 2,
            "dropLoot": [{"item": "canned_beans", "count": 2}]}"#,
    )
    .unwrap()
}

#[test]
fn repo_config_loads() {
    let c = ReclaimConfig::from_repo().expect("data/reclaim.json");
    assert!(c.kills_needed > 0);
    assert!(!c.drop_loot.is_empty());
}

#[test]
fn bad_numbers_are_refused() {
    assert!(ReclaimConfig::from_json(r#"{"killsNeeded": 0, "threatAfter": 0.2, "dropEveryDays": 2, "dropLoot": []}"#).is_err());
    assert!(ReclaimConfig::from_json(r#"{"killsNeeded": 3, "threatAfter": 0.2, "dropEveryDays": 0, "dropLoot": []}"#).is_err());
    assert!(ReclaimConfig::from_json(r#"{"killsNeeded": 3, "threatAfter": 0.2, "dropEveryDays": 2, "dropLoot": [], "outpost": {"interactRangeM": 0}}"#).is_err());
}

#[test]
fn hud_line_shows_kills_and_nest() {
    let c = cfg();
    assert_eq!(c.hud_line(1, 1), "Reclaim: 1/3 zombies, nest: alive");
    assert_eq!(c.hud_line(9, 0), "Reclaim: 3/3 zombies, nest: destroyed");
}

#[test]
fn outpost_loads_from_repo() {
    let c = ReclaimConfig::from_repo().expect("data/reclaim.json");
    assert!(c.outpost.interact_range_m > 0.0);
    assert!(!c.outpost.stock.is_empty());
}

#[test]
fn reclaimed_ids_lists_only_freed_towns() {
    let mut s = ReclaimState::default();
    s.liberate("dusthollow", 1);
    s.liberate("blackwater", 1);
    s.add_kills("halden", 1);
    assert_eq!(s.reclaimed_ids(), vec!["blackwater".to_string(), "dusthollow".to_string()]);
}

#[test]
fn ready_needs_kills_and_no_nests() {
    let c = cfg();
    let mut s = ReclaimState::default();
    s.add_kills("halden", 2);
    assert!(!s.ready("halden", 0, &c));
    s.add_kills("halden", 1);
    assert!(!s.ready("halden", 1, &c));
    assert!(s.ready("halden", 0, &c));
}

#[test]
fn liberate_happens_once() {
    let c = cfg();
    let mut s = ReclaimState::default();
    s.add_kills("dusthollow", 3);
    assert!(s.liberate("dusthollow", 5));
    assert!(!s.liberate("dusthollow", 6));
    assert!(s.is_reclaimed("dusthollow"));
    assert!(!s.ready("dusthollow", 0, &c));
}

#[test]
fn drops_come_every_few_days_only_for_freed_towns() {
    let c = cfg();
    let mut s = ReclaimState::default();
    s.liberate("blackwater", 10);
    assert!(s.due_drops(11, &c).is_empty());
    assert_eq!(s.due_drops(12, &c), vec!["blackwater".to_string()]);
    assert!(s.due_drops(13, &c).is_empty());
    assert_eq!(s.due_drops(14, &c), vec!["blackwater".to_string()]);
}

#[test]
fn save_round_trip() {
    let mut s = ReclaimState::default();
    s.add_kills("halden", 4);
    s.liberate("blackwater", 3);
    let value = s.to_save();
    let mut back = ReclaimState::default();
    back.load_save(&value);
    assert_eq!(back, s);
    back.load_save(&serde_json::json!("junk"));
    assert_eq!(back, s);
}
