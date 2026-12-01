//! R51-07: the horse save list holds more than one horse, and the old save shape still loads.

use game::horses::{HorseCoat, HorseMode, HorseSaveData, TamedHorse, from_save, to_save};
use glam::Vec3;

fn horse(id: u64, coat: HorseCoat, mode: HorseMode, x: f32) -> TamedHorse {
    TamedHorse {
        id,
        wild_uid: Some(id + 100),
        coat,
        name: format!("Horse {id}"),
        mode,
        position: Vec3::new(x, 1.0, -5.0),
        yaw: 0.25,
        clip: "idle".to_string(),
        speed: 0.0,
    }
}

#[test]
fn horse_save_list_of_two_round_trips_with_every_twin_id() {
    let horses = vec![
        horse(1, HorseCoat::Bay, HorseMode::Follow, 3.0),
        horse(2, HorseCoat::Black, HorseMode::Stay, -8.5),
    ];
    let tamed_ids = vec![101, 102];
    let loaded: HorseSaveData = from_save(&to_save(&horses, &tamed_ids));
    assert_eq!(loaded.horses.len(), 2);
    assert_eq!(loaded.tamed_wild_ids, tamed_ids);
    for (rec, orig) in loaded.horses.iter().zip(&horses) {
        assert_eq!(rec.to_horse(), *orig);
    }
}

#[test]
fn horse_save_r50_shape_without_a_horses_key_loads_with_no_horses() {
    // The R50 save has `systems.extra` without a "horses" key: the reader gets an empty value.
    let r50_extra = serde_json::json!({});
    let loaded = from_save(&r50_extra);
    assert!(loaded.horses.is_empty());
    assert!(loaded.tamed_wild_ids.is_empty());
}
