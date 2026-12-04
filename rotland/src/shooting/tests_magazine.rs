//! Magazine save and restore tests (R56-05): loaded rounds come back after save and load.

use std::collections::HashMap;

use save::WeaponsSaveData;

use super::Shooting;

#[test]
fn magazine_round_trip_keeps_rounds() {
    let mut before = Shooting::new(1);
    before.set_magazine("pistol", 7);
    let saved = before.all_magazines();
    assert_eq!(saved, HashMap::from([("pistol".to_string(), 7)]));

    let mut after = Shooting::new(2);
    after.restore_magazines(&saved);
    assert_eq!(after.magazine_rounds("pistol"), Some(7));
}

#[test]
fn magazine_restore_keeps_every_gun() {
    let mut before = Shooting::new(1);
    before.set_magazine("pistol", 3);
    before.set_magazine("rifle", 0);
    before.set_magazine("shotgun", 12);

    let mut after = Shooting::new(2);
    after.restore_magazines(&before.all_magazines());
    assert_eq!(after.magazine_rounds("pistol"), Some(3));
    assert_eq!(after.magazine_rounds("rifle"), Some(0));
    assert_eq!(after.magazine_rounds("shotgun"), Some(12));
}

#[test]
fn magazine_restore_skips_negative() {
    let mut shooting = Shooting::new(1);
    let rounds = HashMap::from([("pistol".to_string(), -1)]);
    shooting.restore_magazines(&rounds);
    assert_eq!(shooting.magazine_rounds("pistol"), None);
    assert!(shooting.all_magazines().is_empty());
}

#[test]
fn magazine_old_save_empty_map_leaves_guns_unset() {
    let mut shooting = Shooting::new(1);
    shooting.restore_magazines(&HashMap::new());
    assert_eq!(shooting.magazine_rounds("pistol"), None);
}

#[test]
fn magazine_save_file_without_magazines_loads() {
    let json = r#"{ "equipped": "pistol" }"#;
    let data: WeaponsSaveData = serde_json::from_str(json).expect("old weapons block loads");
    assert_eq!(data.equipped, "pistol");
    assert!(data.magazines.is_empty());
}

#[test]
fn magazine_save_then_load_matches_for_every_gun() {
    let mut before = Shooting::new(5);
    before.set_magazine("pistol", 4);
    before.set_magazine("smg", 25);
    let json = serde_json::to_string(&WeaponsSaveData::new("smg", before.all_magazines()))
        .expect("serialize");
    let data: WeaponsSaveData = serde_json::from_str(&json).expect("deserialize");

    let mut after = Shooting::new(6);
    after.restore_magazines(&data.magazines);
    for id in ["pistol", "smg"] {
        assert_eq!(after.magazine_rounds(id), before.magazine_rounds(id), "gun {id}");
    }
}
