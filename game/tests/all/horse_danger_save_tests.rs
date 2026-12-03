//! Horse health in the save (R53-09): hp, dead and flee state round-trip, old saves load healthy,
//! and a dead horse keeps its wild uid so it never respawns wild. Names contain `horse_heal_save`.

use game::horses::care::HorseCare;
use game::horses::danger::{DangerConfig, HorseHealth, HorseMood};
use game::horses::{HorseCoat, HorseMode, TamedHorse, from_save, to_save_with_health};
use glam::Vec3;

fn horse() -> TamedHorse {
    TamedHorse {
        id: 77,
        wild_uid: Some(77),
        coat: HorseCoat::Bay,
        name: "Ash".to_string(),
        mode: HorseMode::Follow,
        position: Vec3::new(3.0, 1.0, -4.0),
        yaw: 0.25,
        clip: "idle".to_string(),
        speed: 0.0,
    }
}

#[test]
fn horse_heal_save_hp_flee_and_alive_round_trip() {
    let cfg = DangerConfig::default();
    let health = HorseHealth::from_saved(40.0, false, 2.0, &cfg);
    assert_eq!(health.mood, HorseMood::Fleeing, "a horse saved with flee time is still fleeing");
    let value = to_save_with_health(&[horse()], &[77], &HorseCare::default(), &health);
    let back = from_save(&value);
    let rec = back.horses.first().expect("the horse is saved");
    assert_eq!(rec.hp, 40.0);
    assert_eq!(rec.flee_s, 2.0);
    assert!(!rec.dead);
    let restored = HorseHealth::from_saved(rec.hp, rec.dead, rec.flee_s, &cfg);
    assert_eq!(restored.hp, 40.0);
    assert!(restored.is_fleeing());
    assert_eq!(restored.flee_s, 2.0);
}

#[test]
fn horse_heal_save_old_r52_record_loads_at_full_health() {
    let cfg = DangerConfig::default();
    let full = HorseHealth::new(&cfg);
    // An R52 save: the same record with no hp, dead or flee_s keys
    let mut value = to_save_with_health(&[horse()], &[77], &HorseCare::default(), &full);
    let rec = value["horses"][0].as_object_mut().expect("a record object");
    rec.remove("hp");
    rec.remove("dead");
    rec.remove("flee_s");
    let back = from_save(&value);
    let rec = back.horses.first().expect("the old horse still loads");
    assert_eq!(rec.hp, 100.0, "old saves load at full health");
    assert!(!rec.dead, "old saves load alive");
    assert_eq!(rec.flee_s, 0.0, "old saves load not fleeing");
    let restored = HorseHealth::from_saved(rec.hp, rec.dead, rec.flee_s, &cfg);
    assert_eq!(restored.mood, HorseMood::Calm);
    assert_eq!(restored.hp, cfg.max_health);
}

#[test]
fn horse_heal_save_dead_record_keeps_its_wild_uid() {
    let cfg = DangerConfig::default();
    let mut health = HorseHealth::new(&cfg);
    health.take_hit(1000.0, false, &cfg);
    assert!(health.is_dead());
    let value = to_save_with_health(&[horse()], &[77], &HorseCare::default(), &health);
    let back = from_save(&value);
    let rec = back.horses.first().expect("the body is saved while it is there");
    assert!(rec.dead, "the record says dead");
    assert_eq!(back.tamed_wild_ids, vec![77], "the wild uid stays: it never respawns wild");
    let restored = HorseHealth::from_saved(rec.hp, rec.dead, rec.flee_s, &cfg);
    assert!(restored.is_dead(), "a dead horse stays dead after a load");
}
