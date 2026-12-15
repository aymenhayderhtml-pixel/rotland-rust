use super::*;

const TINY: &str = r#"{
  "title": "Test",
  "acts": [
    { "id": "a", "title": "A", "world": "hospital",
      "notes": [
        { "id": "n1", "title": "One", "text": "first", "pos": [0.0, 0.0, 0.0] },
        { "id": "n2", "title": "Two", "text": "second", "pos": [1.0, 0.0, 0.0] } ],
      "reward": [ { "item": "bandage", "count": 2 } ] },
    { "id": "b", "title": "B", "world": "mine",
      "notes": [ { "id": "n3", "title": "Three", "text": "third", "pos": [0.0, 0.0, 0.0] } ] }
  ],
  "ending": {
    "title": "End", "text": "over",
    "choices": [ { "id": "x", "text": "pick x" }, { "id": "y", "text": "pick y" } ],
    "reward": []
  }
}"#;

fn config() -> MainQuestConfig {
    MainQuestConfig::from_json(TINY).expect("tiny config parses")
}

#[test]
fn a_note_is_read_once() {
    let cfg = config();
    let mut state = MainQuestState::new();
    let first = state.record_item(&cfg, "n1");
    assert_eq!(first.len(), 1);
    assert!(matches!(first[0], QuestEvent::NoteRead { .. }));
    assert!(state.record_item(&cfg, "n1").is_empty());
}

#[test]
fn other_items_do_nothing() {
    let cfg = config();
    let mut state = MainQuestState::new();
    assert!(state.record_item(&cfg, "bandage").is_empty());
    assert!(!state.is_read("bandage"));
}

#[test]
fn finding_all_notes_of_an_act_finishes_it_and_pins_the_next() {
    let cfg = config();
    let mut state = MainQuestState::new();
    assert_eq!(state.pin_world(&cfg), Some("hospital"));
    state.record_item(&cfg, "n1");
    assert!(!state.is_act_done("a"));
    let events = state.record_item(&cfg, "n2");
    assert!(events.iter().any(|e| matches!(e, QuestEvent::ActDone { act_id, .. } if act_id == "a")));
    assert!(state.is_act_done("a"));
    assert_eq!(state.pin_world(&cfg), Some("mine"));
}

#[test]
fn the_last_act_gives_the_ending_and_one_choice() {
    let cfg = config();
    let mut state = MainQuestState::new();
    state.record_item(&cfg, "n1");
    state.record_item(&cfg, "n2");
    let events = state.record_item(&cfg, "n3");
    assert!(events.iter().any(|e| matches!(e, QuestEvent::Finished { .. })));
    assert!(state.is_finished(&cfg));
    assert_eq!(state.pin_world(&cfg), None);
    assert_eq!(state.choose(&cfg, "x"), Some("pick x".to_string()));
    assert_eq!(state.choose(&cfg, "y"), None);
    assert_eq!(state.chosen(), Some("x"));
}

#[test]
fn no_choice_before_the_story_is_over() {
    let cfg = config();
    let mut state = MainQuestState::new();
    assert_eq!(state.choose(&cfg, "x"), None);
    assert_eq!(state.chosen(), None);
}

#[test]
fn progress_survives_a_save() {
    let cfg = config();
    let mut state = MainQuestState::new();
    state.record_item(&cfg, "n1");
    state.record_item(&cfg, "n2");
    let saved = state.to_save();
    let mut loaded = MainQuestState::new();
    loaded.from_save(&saved).expect("loads");
    assert_eq!(loaded, state);
    assert!(loaded.is_act_done("a"));
}

#[test]
fn a_damaged_save_resets_to_nothing_read() {
    let mut state = MainQuestState::new();
    let bad = serde_json::json!({ "read": 5 });
    assert!(state.from_save(&bad).is_err());
    assert_eq!(state, MainQuestState::new());
}

#[test]
fn bad_configs_are_refused() {
    let no_notes = TINY.replace(
        r#"{ "id": "b", "title": "B", "world": "mine",
      "notes": [ { "id": "n3", "title": "Three", "text": "third", "pos": [0.0, 0.0, 0.0] } ] }"#,
        r#"{ "id": "b", "title": "B", "world": "mine", "notes": [] }"#,
    );
    assert!(MainQuestConfig::from_json(&no_notes).is_err());
    let dup = TINY.replace(r#""id": "n3""#, r#""id": "n1""#);
    assert!(MainQuestConfig::from_json(&dup).is_err());
}

#[test]
fn the_repo_story_loads() {
    let cfg = MainQuestConfig::from_repo().expect("data/main_quest.json loads");
    assert_eq!(cfg.acts.len(), 5);
    assert!(cfg.acts.iter().all(|a| a.notes.len() >= 2));
}

#[test]
fn notes_and_tapes_get_different_props() {
    let cfg = config();
    assert!(cfg.props.scale > 0.0);
    let paper = QuestNote { id: "p".into(), title: "Ward log".into(), text: "x".into(), pos: [0.0; 3] };
    let tape = QuestNote { title: "Lab tape: day 9".into(), ..paper.clone() };
    assert_eq!(cfg.note_prop(&paper), cfg.props.note);
    assert_eq!(cfg.note_prop(&tape), cfg.props.tape);
    assert_ne!(cfg.props.note, cfg.props.tape);
}
