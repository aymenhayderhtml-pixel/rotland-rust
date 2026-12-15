//! Tests for the setup screen's points and start checks.

use game::professions::{NewGameSetup, ProfessionsData, TraitsData};

use super::NewGameSetupState;

const PROFESSIONS: &str = r#"{
    "startingPoints": 2,
    "maxTraits": 3,
    "professions": [
        { "id": "medic", "name": "Medic", "kit": [ { "id": "bandage", "count": 4 } ] },
        { "id": "cook", "name": "Cook" }
    ]
}"#;

const TRAITS: &str = r#"{
    "traits": [
        { "id": "strong", "name": "Strong", "cost": 2 },
        { "id": "lucky", "name": "Lucky", "cost": 1 },
        { "id": "weak", "name": "Weak", "cost": -2 }
    ]
}"#;

fn state() -> NewGameSetupState {
    let data = ProfessionsData::from_json(PROFESSIONS).expect("professions");
    NewGameSetupState {
        setup: NewGameSetup::fresh(&data),
        professions: Some(data),
        traits: Some(TraitsData::from_json(TRAITS).expect("traits")),
        ..NewGameSetupState::default()
    }
}

#[test]
fn points_go_down_and_up() {
    let mut s = state();
    assert_eq!(s.points_left(), 2);
    assert!(s.toggle_trait("strong"));
    assert_eq!(s.points_left(), 0);
    assert!(!s.can_toggle("lucky"));
    assert!(s.toggle_trait("weak"));
    assert_eq!(s.points_left(), 2);
    assert!(s.can_toggle("lucky"));
}

#[test]
fn starts_when_a_profession_is_picked() {
    let mut s = state();
    assert_eq!(s.setup.profession, "medic");
    assert!(s.can_start());
    s.setup.profession = "nobody".to_string();
    assert!(!s.can_start());
    s.setup.profession = "cook".to_string();
    assert!(s.can_start());
}

#[test]
fn open_keeps_the_slot_and_reloads_nothing() {
    let mut s = state();
    s.open(2);
    assert_eq!(s.slot, 2);
    assert_eq!(s.setup.profession, "medic");
}

fn boon(id: &str) -> game::endgame::BoonDef {
    game::endgame::BoonDef {
        id: id.to_string(),
        label: format!("Boon {id}"),
        kind: game::endgame::BoonKind::XpPercent { percent: 5.0 },
    }
}

#[test]
fn boons_fill_once_and_the_first_is_picked() {
    let mut s = state();
    s.set_boons(vec![boon("a"), boon("b")]);
    assert_eq!(s.picked_boon.as_deref(), Some("a"));
    s.picked_boon = Some("b".to_string());
    s.set_boons(vec![boon("a")]);
    assert_eq!(s.picked_boon.as_deref(), Some("b"), "a second fill is ignored");
    s.open(2);
    assert!(s.boons.is_empty(), "another slot clears the picker");
    assert_eq!(s.picked_boon, None);
}
