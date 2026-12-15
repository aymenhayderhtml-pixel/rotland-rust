//! R52-09: a saddled, fed, named horse round-trips through the save; old and malformed saves load safely.

use game::horses::care::{FED_START, HorseCare};
use game::horses::{HorseCoat, HorseMode, TamedHorse, from_save, to_save_with_care};
use glam::Vec3;

fn ridden_horse() -> TamedHorse {
    TamedHorse {
        id: 7,
        wild_uid: Some(107),
        coat: HorseCoat::Chestnut,
        name: "Ash".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(12.0, 1.0, -4.5),
        yaw: 0.5,
        clip: "idle".to_string(),
        speed: 0.0,
    }
}

#[test]
fn saddled_fed_named_horse_round_trips() {
    let horses = vec![ridden_horse()];
    let care = HorseCare {
        fed: 42.5,
        saddled: true,
        barded: true,
        name: "Ash".to_string(),
    };
    let loaded = from_save(&to_save_with_care(&horses, &[107], &care));
    assert_eq!(loaded.horses.len(), 1);
    let rec = &loaded.horses[0];
    assert!(rec.saddled, "saddle must survive the save");
    assert!(rec.barded, "barding must survive the save");
    assert!((rec.fed - 42.5).abs() < 1e-4, "fed must survive, got {}", rec.fed);
    assert_eq!(rec.name, "Ash");
    assert_eq!(loaded.care.fed, rec.fed);
    assert!(loaded.care.saddled);
    assert!(loaded.care.barded);
    assert_eq!(loaded.care.name, "Ash");
    assert_eq!(rec.to_horse(), horses[0]);
}

#[test]
fn r51_shaped_record_without_fed_or_saddled_loads_fed_and_unsaddled() {
    // An R51 save record: no `fed`, no `saddled`.
    let r51 = serde_json::json!({
        "horses": [{
            "id": 7, "wild_uid": 107, "coat": "Bay", "name": "Ash", "mode": "Follow",
            "x": 1.0, "y": 1.0, "z": 2.0, "yaw": 0.0
        }],
        "tamed_wild_ids": [107]
    });
    let loaded = from_save(&r51);
    assert_eq!(loaded.horses.len(), 1);
    let rec = &loaded.horses[0];
    assert_eq!(rec.fed, FED_START, "R51 save must load fed at {FED_START}");
    assert!(!rec.saddled, "R51 save must load not saddled");
    assert!(!loaded.care.saddled);
    assert_eq!(loaded.care.fed, FED_START);
}

#[test]
fn malformed_fed_string_falls_back_to_default_without_panic() {
    let bad = serde_json::json!({
        "horses": [{
            "id": 7, "name": "Ash", "x": 1.0, "y": 1.0, "z": 2.0, "yaw": 0.0,
            "fed": "lots", "saddled": true
        }],
        "tamed_wild_ids": []
    });
    let loaded = from_save(&bad);
    assert_eq!(loaded.horses.len(), 1, "the record itself must still load");
    assert_eq!(loaded.horses[0].fed, FED_START);
    assert!(loaded.horses[0].saddled);
}
