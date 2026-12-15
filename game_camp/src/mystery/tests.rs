use super::*;

#[test]
fn repo_data_loads_with_unique_ids() {
    let config = MysteryConfig::from_repo().expect("data/mystery.json");
    assert_eq!(config.total(), 24);
    assert!(config.validate().is_ok());
}

#[test]
fn duplicate_ids_are_refused() {
    let raw = r#"{"fragments":[
        {"id":"a","kind":"note","text":"x","where":"camp","pos":[1,2]},
        {"id":"a","kind":"symbol","text":"y","where":"camp","pos":[3,4]}]}"#;
    assert!(MysteryConfig::from_json(raw).is_err());
}

#[test]
fn find_and_count_track_found_fragments() {
    let config = MysteryConfig::from_repo().expect("data/mystery.json");
    let first = config.fragments[0].id.clone();
    assert!(config.find(&first).is_some());
    assert!(config.find("no_such_id").is_none());
    let mut state = MysteryState::default();
    assert!(state.find(&first));
    assert!(!state.find(&first));
    assert_eq!(state.count(), 1);
}

#[test]
fn save_round_trip_and_old_saves_start_empty() {
    let mut state = MysteryState::default();
    state.find("mf_01");
    state.reached_heart = true;
    let back = MysteryState::from_save(&state.to_save());
    assert_eq!(back, state);
    assert_eq!(MysteryState::from_save(&serde_json::Value::Null), MysteryState::default());
}
