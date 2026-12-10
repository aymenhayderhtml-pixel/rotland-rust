//! Tests for trap placement parts, the check timer and the `traps` save.

use game::traps::TrapConfigData;
use glam::Vec3;

use super::{TrapPlay, is_trap_part};

#[test]
fn every_trap_kind_has_a_trap_build_part() {
    let cfg = TrapConfigData::from_repo().expect("data/traps.json");
    for (kind, def) in &cfg.kinds {
        assert!(
            is_trap_part(&def.part),
            "{kind}: {} is not a trap part",
            def.part
        );
        assert!(
            cfg.kind_for_part(&def.part).is_some(),
            "{kind}: part not found back"
        );
        assert!(
            cfg.kind_for_item(&def.item).is_some(),
            "{kind}: item not found back"
        );
    }
}

#[test]
fn placing_and_saving_keeps_the_trap() {
    let mut play = TrapPlay::default();
    assert!(play.place("spike_strip", Vec3::new(1.0, 0.0, 2.0), 0.5));
    assert_eq!(play.traps.len(), 1);
    let saved = play.to_save();
    let mut loaded = TrapPlay::default();
    loaded.load_from_save(&saved);
    assert_eq!(loaded.traps.len(), 1);
    assert_eq!(loaded.traps.list[0].kind, "spike_strip");
    assert_eq!(loaded.traps.list[0].position, Vec3::new(1.0, 0.0, 2.0));
    assert_eq!(loaded.traps.list[0].yaw, 0.5);
}

#[test]
fn removing_gives_the_item_back() {
    let mut play = TrapPlay::default();
    assert!(play.place("barbed_wire", Vec3::ZERO, 0.0));
    assert_eq!(
        play.remove_nearest(Vec3::new(0.5, 0.0, 0.0)),
        Some("trap_barbed_wire".to_string())
    );
    assert!(play.traps.is_empty());
    assert_eq!(play.remove_nearest(Vec3::ZERO), None);
}

#[test]
fn the_check_timer_waits_for_its_interval() {
    let mut play = TrapPlay::default();
    assert_eq!(play.check_delay(0.1, 0.25), None);
    assert_eq!(play.check_delay(0.1, 0.25), None);
    let elapsed = play.check_delay(0.1, 0.25).expect("the interval passed");
    assert!((elapsed - 0.3).abs() < 1e-5);
    assert_eq!(play.check_delay(0.1, 0.25), None);
}
