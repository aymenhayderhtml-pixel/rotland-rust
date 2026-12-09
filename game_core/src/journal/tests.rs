//! Unit tests for the auto journal.

use super::*;

const SAMPLE: &str = r#"
{
  "see": { "zombieMetres": 30.0, "animalMetres": 20.0, "oreMetres": 10.0 },
  "zombies": [
    { "id": "walker", "name": "Walker", "text": "Slow.", "weak": "The head." },
    { "id": "brute", "name": "Brute", "text": "Big." }
  ],
  "animals": [ { "id": "deer", "name": "Deer", "text": "Shy." } ],
  "ores": [ { "id": "iron", "name": "Iron ore", "text": "Heavy." } ],
  "recipes": [ { "id": "bandage", "name": "Bandage", "text": "Cloth." } ],
  "factions": [ { "id": "free_traders", "name": "Free Traders", "text": "Trade." } ],
  "notes": []
}
"#;

fn sample_journal() -> Journal {
    Journal::new(JournalData::from_json(SAMPLE).expect("sample journal parses"))
}

#[test]
fn category_keys_round_trip() {
    for category in JournalCategory::ALL {
        assert_eq!(JournalCategory::from_key(category.key()), Some(category));
        assert!(!category.label().is_empty());
    }
    assert_eq!(JournalCategory::from_key("nope"), None);
}

#[test]
fn data_parses_entries_per_page() {
    let data = JournalData::from_json(SAMPLE).unwrap();
    assert_eq!(data.count(JournalCategory::Zombies), 2);
    assert_eq!(data.count(JournalCategory::Notes), 0);
    let walker = data.entry(JournalCategory::Zombies, "walker").unwrap();
    assert_eq!(walker.name, "Walker");
    assert_eq!(walker.weak.as_deref(), Some("The head."));
    let brute = data.entry(JournalCategory::Zombies, "brute").unwrap();
    assert_eq!(brute.weak, None);
}

#[test]
fn data_rejects_duplicate_ids_on_one_page() {
    let text = r#"{ "zombies": [
        { "id": "walker", "name": "Walker", "text": "a" },
        { "id": "walker", "name": "Walker again", "text": "b" }
    ] }"#;
    let err = JournalData::from_json(text).unwrap_err();
    assert!(err.contains("walker"), "{err}");
}

#[test]
fn data_rejects_an_empty_id() {
    let text = r#"{ "animals": [ { "id": "", "name": "?", "text": "?" } ] }"#;
    assert!(JournalData::from_json(text).is_err());
}

#[test]
fn same_id_may_live_on_two_pages() {
    let text = r#"{
        "zombies": [ { "id": "shared", "name": "Z", "text": "" } ],
        "animals": [ { "id": "shared", "name": "A", "text": "" } ]
    }"#;
    assert!(JournalData::from_json(text).is_ok());
}

#[test]
fn unlock_happens_once() {
    let mut journal = sample_journal();
    assert!(!journal.has(JournalCategory::Zombies, "walker"));
    assert!(journal.see_zombie("walker"));
    assert!(journal.has(JournalCategory::Zombies, "walker"));
    assert!(!journal.see_zombie("walker"), "second sighting is not new");
}

#[test]
fn unknown_ids_are_not_unlocked() {
    let mut journal = sample_journal();
    assert!(!journal.see_zombie("not_a_zombie"));
    assert!(!journal.has(JournalCategory::Zombies, "not_a_zombie"));
    // An id from another page does not leak in either.
    assert!(!journal.see_zombie("deer"));
    assert!(!journal.has(JournalCategory::Zombies, "deer"));
}

#[test]
fn entries_keep_the_data_order() {
    let mut journal = sample_journal();
    journal.see_zombie("brute");
    journal.see_zombie("walker");
    let ids: Vec<&str> = journal
        .entries(JournalCategory::Zombies)
        .iter()
        .map(|e| e.id.as_str())
        .collect();
    assert_eq!(ids, ["walker", "brute"], "file order, not unlock order");
    assert_eq!(journal.unlocked_count(JournalCategory::Zombies), 2);
    assert_eq!(journal.total_count(JournalCategory::Zombies), 2);
}

#[test]
fn save_round_trip_keeps_unlocked_entries() {
    let mut journal = sample_journal();
    journal.see_zombie("walker");
    journal.see_animal("deer");
    journal.mine_ore("iron");
    journal.learn_recipe("bandage");
    journal.meet_faction("free_traders");
    let saved = journal.to_save();

    let mut loaded = sample_journal();
    loaded.from_save(&saved);
    assert_eq!(loaded, journal);
    assert!(loaded.has(JournalCategory::Animals, "deer"));
}

#[test]
fn from_save_drops_entries_missing_from_the_data() {
    let mut journal = sample_journal();
    journal.from_save(&serde_json::json!({
        "seen": ["zombies/walker", "zombies/gone", "unknown/deer", "no-slash"]
    }));
    assert!(journal.has(JournalCategory::Zombies, "walker"));
    assert!(!journal.has(JournalCategory::Zombies, "gone"));
    assert_eq!(journal.unlocked_count(JournalCategory::Animals), 0);
}

#[test]
fn from_save_without_the_key_clears() {
    let mut journal = sample_journal();
    journal.see_zombie("walker");
    journal.from_save(&serde_json::json!({}));
    assert_eq!(journal.unlocked_count(JournalCategory::Zombies), 0);
}

#[test]
fn see_distances_come_from_the_data() {
    let journal = sample_journal();
    assert_eq!(journal.see_zombie_metres(), 30.0);
    assert_eq!(journal.see_animal_metres(), 20.0);
    assert_eq!(journal.see_ore_metres(), 10.0);
}

#[test]
fn see_distances_have_defaults() {
    let data = JournalData::from_json("{}").unwrap();
    assert_eq!(data.see, SeeDistances::default());
    assert_eq!(data.see.metres(JournalCategory::Zombies), 45.0);
    assert_eq!(data.see.metres(JournalCategory::Recipes), 0.0);
}

#[test]
fn the_real_journal_data_loads() {
    let data = JournalData::from_repo().expect("data/journal.json parses");
    assert!(data.count(JournalCategory::Zombies) > 0);
    assert!(data.count(JournalCategory::Animals) > 0);
}
