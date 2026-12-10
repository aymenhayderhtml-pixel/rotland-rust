//! Tests for trap triggering, wear and the `traps` save.

use std::collections::HashMap;

use glam::Vec3;

use super::config::{TrapConfigData, TrapKindDef};
use super::state::Traps;
use super::trigger::{TrapEvent, TrapTarget};

fn kind(part: &str) -> TrapKindDef {
    TrapKindDef {
        name: part.to_string(),
        part: part.to_string(),
        item: format!("{part}_item"),
        model: part.to_string(),
        damage: 10.0,
        slow_seconds: 0.5,
        radius_m: 2.0,
        uses: 2,
        ..Default::default()
    }
}

fn cfg() -> TrapConfigData {
    let mut kinds = HashMap::new();
    kinds.insert("spike".to_string(), kind("trap_spike"));
    kinds.insert(
        "turret".to_string(),
        TrapKindDef {
            range_m: 15.0,
            ammo_per_shot: 1,
            max_ammo: 10,
            power_per_shot: 2.0,
            damage: 5.0,
            uses: 5,
            ..kind("trap_turret")
        },
    );
    kinds.insert(
        "flare".to_string(),
        TrapKindDef {
            damage: 0.0,
            slow_seconds: 0.0,
            noise_radius_m: 10.0,
            light_radius_m: 8.0,
            light_seconds: 2.0,
            uses: 1,
            ..kind("trap_flare")
        },
    );
    TrapConfigData {
        active_range_m: 50.0,
        check_every_s: 0.25,
        remove_range_m: 3.0,
        interact_range_m: 3.0,
        kinds,
    }
}

fn target(id: u64, x: f32) -> TrapTarget {
    TrapTarget {
        id,
        position: Vec3::new(x, 0.0, 0.0),
    }
}

#[test]
fn a_trap_hits_only_inside_its_radius() {
    let cfg = cfg();
    let mut traps = Traps::default();
    traps.place("spike", &cfg, Vec3::ZERO, 0.0).expect("placed");
    assert!(traps.tick(&cfg, 0.25, &[target(1, 10.0)], false).is_empty());
    assert_eq!(traps.list[0].uses_left, 2);
    let events = traps.tick(&cfg, 0.25, &[target(1, 1.0)], false);
    assert_eq!(
        events,
        vec![TrapEvent::Hit {
            trap: 0,
            zombie: 1,
            damage: 10.0,
            slow_seconds: 0.5
        }]
    );
    assert_eq!(traps.list[0].uses_left, 1);
}

#[test]
fn a_trap_wears_out_after_its_uses() {
    let cfg = cfg();
    let mut traps = Traps::default();
    traps.place("spike", &cfg, Vec3::ZERO, 0.0).expect("placed");
    let near = [target(1, 0.5)];
    assert_eq!(traps.tick(&cfg, 0.25, &near, false).len(), 1);
    assert_eq!(traps.len(), 1);
    assert_eq!(traps.tick(&cfg, 0.25, &near, false).len(), 1);
    assert!(traps.is_empty(), "two uses and it is gone");
}

#[test]
fn a_trap_waits_for_its_cooldown() {
    let mut cfg = cfg();
    cfg.kinds.get_mut("spike").unwrap().cooldown_s = 1.0;
    let mut traps = Traps::default();
    traps.place("spike", &cfg, Vec3::ZERO, 0.0).expect("placed");
    let near = [target(1, 0.5)];
    assert_eq!(traps.tick(&cfg, 0.25, &near, false).len(), 1);
    assert!(
        traps.tick(&cfg, 0.5, &near, false).is_empty(),
        "still cooling down"
    );
    assert_eq!(traps.tick(&cfg, 0.5, &near, false).len(), 1, "cooled down");
}

#[test]
fn the_turret_needs_power_and_ammo() {
    let cfg = cfg();
    let mut traps = Traps::default();
    traps
        .place("turret", &cfg, Vec3::ZERO, 0.0)
        .expect("placed");
    let near = [target(7, 10.0)];
    assert!(
        traps.tick(&cfg, 0.25, &near, true).is_empty(),
        "no ammo, no shot"
    );
    traps.list[0].ammo = 5;
    assert!(
        traps.tick(&cfg, 0.25, &near, false).is_empty(),
        "no power, no shot"
    );
    assert_eq!(traps.list[0].ammo, 5, "a dry shot uses no ammo");
    let events = traps.tick(&cfg, 0.25, &near, true);
    assert_eq!(events.len(), 1);
    if let TrapEvent::Shot {
        zombie,
        damage,
        ammo_used,
        power,
        ..
    } = &events[0]
    {
        assert_eq!((*zombie, *damage, *ammo_used, *power), (7, 5.0, 1, 2.0));
    } else {
        panic!("expected a shot, got {:?}", events[0]);
    }
    assert_eq!(traps.list[0].ammo, 4);
    assert_eq!(traps.list[0].uses_left, 4);
}

#[test]
fn the_turret_ignores_targets_out_of_range() {
    let cfg = cfg();
    let mut traps = Traps::default();
    traps
        .place("turret", &cfg, Vec3::ZERO, 0.0)
        .expect("placed");
    traps.list[0].ammo = 5;
    assert!(traps.tick(&cfg, 0.25, &[target(7, 20.0)], true).is_empty());
}

#[test]
fn the_flare_makes_noise_once_then_lights() {
    let cfg = cfg();
    let mut traps = Traps::default();
    traps.place("flare", &cfg, Vec3::ZERO, 0.0).expect("placed");
    let near = [target(1, 1.0)];
    let first = traps.tick(&cfg, 0.25, &near, false);
    assert_eq!(first.len(), 1);
    match &first[0] {
        TrapEvent::Flare {
            noise_radius,
            light_radius,
            ..
        } => {
            assert_eq!(*noise_radius, 10.0);
            assert_eq!(*light_radius, 8.0);
        }
        other => panic!("expected a flare, got {other:?}"),
    }
    let second = traps.tick(&cfg, 0.5, &[], false);
    assert_eq!(second.len(), 1);
    match &second[0] {
        TrapEvent::Flare {
            noise_radius,
            light_radius,
            ..
        } => {
            assert_eq!(*noise_radius, 0.0, "the noise pops once");
            assert_eq!(*light_radius, 8.0, "the light keeps burning");
        }
        other => panic!("expected a light, got {other:?}"),
    }
    traps.tick(&cfg, 2.0, &[], false);
    assert!(traps.is_empty(), "burned out and gone");
}

#[test]
fn traps_save_and_load_back() {
    let cfg = cfg();
    let mut traps = Traps::default();
    traps
        .place("spike", &cfg, Vec3::new(1.0, 2.0, 3.0), 0.5)
        .expect("placed");
    traps
        .place("flare", &cfg, Vec3::new(-1.0, 0.0, 2.0), 1.5)
        .expect("placed");
    traps.list[0].uses_left = 1;
    traps.list[0].ammo = 7;
    let saved = traps.to_save();

    let mut loaded = Traps::default();
    loaded.load_save(&saved);
    assert_eq!(loaded.list.len(), 2);
    assert_eq!(loaded.list[0].kind, "spike");
    assert_eq!(loaded.list[0].position, Vec3::new(1.0, 2.0, 3.0));
    assert_eq!(loaded.list[0].uses_left, 1);
    assert_eq!(loaded.list[0].ammo, 7);
    assert_eq!(loaded.list[1].kind, "flare");
    assert_eq!(
        loaded.to_save(),
        saved,
        "a full round trip keeps every saved field"
    );
}

#[test]
fn a_broken_save_is_ignored() {
    let mut traps = Traps::default();
    traps.load_save(&serde_json::json!({ "traps": [{ "noKind": 1 }, 3] }));
    assert!(traps.is_empty());
}

#[test]
fn remove_nearest_takes_the_closest_trap() {
    let cfg = cfg();
    let mut traps = Traps::default();
    let a = traps.place("spike", &cfg, Vec3::ZERO, 0.0).expect("placed");
    let b = traps
        .place("spike", &cfg, Vec3::new(5.0, 0.0, 0.0), 0.0)
        .expect("placed");
    assert_eq!(
        traps
            .remove_nearest(Vec3::new(4.0, 0.0, 0.0), 3.0)
            .map(|t| t.id),
        Some(b)
    );
    assert_eq!(traps.remove_nearest(Vec3::new(4.0, 0.0, 0.0), 3.0), None);
    assert_eq!(traps.remove_nearest(Vec3::ZERO, 1.0).map(|t| t.id), Some(a));
}
