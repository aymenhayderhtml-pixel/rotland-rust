//! Timers and radius math of the gadgets.

use std::collections::HashMap;

use glam::Vec3;

use super::*;
use crate::grenade::ActiveGrenade;

fn def(effect: GadgetEffect) -> GadgetKindDef {
    GadgetKindDef {
        name: "Test".to_string(),
        item: "test_item".to_string(),
        model: "test_model".to_string(),
        effect,
        fuse_s: 0.2,
        duration_s: 2.0,
        radius_m: 5.0,
        pulse_every_s: 0.5,
        light_radius_m: 10.0,
        lure_radius_m: 20.0,
        damage: 40.0,
        hold_seconds: 1.0,
        blast_radius_m: 9.0,
        max_damage: 200.0,
        min_edge_frac: 0.2,
        knockback: 6.0,
        noise_radius_m: 80.0,
    }
}

fn cfg() -> GadgetsConfigData {
    let mut kinds = HashMap::new();
    kinds.insert(
        "smoke".to_string(),
        GadgetKindDef {
            item: "smoke_item".to_string(),
            ..def(GadgetEffect::Smoke)
        },
    );
    kinds.insert(
        "flare".to_string(),
        GadgetKindDef {
            item: "flare_item".to_string(),
            ..def(GadgetEffect::Flare)
        },
    );
    kinds.insert(
        "decoy".to_string(),
        GadgetKindDef {
            item: "decoy_item".to_string(),
            ..def(GadgetEffect::Decoy)
        },
    );
    kinds.insert(
        "trap".to_string(),
        GadgetKindDef {
            item: "trap_item".to_string(),
            ..def(GadgetEffect::BearTrap)
        },
    );
    kinds.insert(
        "c4".to_string(),
        GadgetKindDef {
            item: "c4_item".to_string(),
            ..def(GadgetEffect::C4)
        },
    );
    GadgetsConfigData {
        kinds,
        ..Default::default()
    }
}

#[test]
fn the_data_file_loads_every_gadget_kind() {
    let cfg = GadgetsConfigData::from_repo().expect("data/gadgets.json");
    for kind in [
        "smoke_grenade",
        "hand_flare",
        "noise_decoy",
        "bear_trap",
        "c4_charge",
        "detonator",
    ] {
        assert!(cfg.kinds.contains_key(kind), "missing gadget kind {kind}");
    }
    for (id, def) in &cfg.kinds {
        assert!(
            cfg.kind_for_item(&def.item)
                .is_some_and(|(k, _)| k == id.as_str()),
            "{id}: its item {} is not found back",
            def.item,
        );
    }
}

#[test]
fn a_broken_file_is_an_error() {
    assert!(GadgetsConfigData::from_json("not json").is_err());
    assert!(GadgetsConfigData::from_json(r#"{"kinds": {}}"#).is_err());
}

#[test]
fn a_smoke_cloud_lasts_its_seconds_then_leaves() {
    let cfg = cfg();
    let mut g = Gadgets::default();
    g.activate("smoke", cfg.kinds.get("smoke").unwrap(), Vec3::ZERO, 0.0);
    let first = g.tick(&cfg, 1.0, &[]);
    let Some(GadgetEvent::Smoke { remaining, .. }) = first.iter().find(|e| matches!(e, GadgetEvent::Smoke { .. })) else {
        panic!("no smoke event: {first:?}");
    };
    assert!((remaining - 1.0).abs() < 1e-5, "remaining {remaining}");
    assert_eq!(g.list.len(), 1);
    let last = g.tick(&cfg, 1.5, &[]);
    assert!(last.iter().any(|e| matches!(e, GadgetEvent::Done { .. })));
    assert!(g.list.is_empty());
}

#[test]
fn smoke_covers_inside_its_radius_only() {
    let cfg = cfg();
    let mut g = Gadgets::default();
    g.activate("smoke", cfg.kinds.get("smoke").unwrap(), Vec3::ZERO, 0.0);
    assert!(g.smoke_covers(Vec3::new(3.0, 1.0, 0.0)));
    assert!(!g.smoke_covers(Vec3::new(6.0, 0.0, 0.0)));
}

#[test]
fn blast_damage_falls_off_to_the_edge() {
    assert_eq!(blast_damage(0.0, 6.0, 150.0, 0.2), 150.0);
    assert!((blast_damage(6.0, 6.0, 150.0, 0.2) - 30.0).abs() < 1e-4);
    assert_eq!(blast_damage(6.1, 6.0, 150.0, 0.2), 0.0);
    let mid = blast_damage(3.0, 6.0, 150.0, 0.2);
    assert!(mid < 150.0 && mid > 30.0, "mid {mid}");
}

#[test]
fn nearest_target_ignores_the_far_ones() {
    let targets = [
        GadgetTarget { id: 1, position: Vec3::new(4.0, 0.0, 0.0) },
        GadgetTarget { id: 2, position: Vec3::new(1.0, 0.0, 0.0) },
        GadgetTarget { id: 3, position: Vec3::new(30.0, 0.0, 0.0) },
    ];
    let hit = nearest_target(&targets, Vec3::ZERO, 5.0).unwrap();
    assert_eq!(hit.id, 2);
    assert!(nearest_target(&targets, Vec3::new(100.0, 0.0, 0.0), 5.0).is_none());
}

#[test]
fn a_decoy_beeps_then_pops() {
    let cfg = cfg();
    let mut g = Gadgets::default();
    g.activate("decoy", cfg.kinds.get("decoy").unwrap(), Vec3::ZERO, 0.0);
    let first = g.tick(&cfg, 0.5, &[]);
    assert!(first.iter().any(|e| matches!(e, GadgetEvent::Lure { .. })));
    let last = g.tick(&cfg, 2.0, &[]);
    assert!(last.iter().any(|e| matches!(e, GadgetEvent::DecoyPop { .. })));
    assert!(g.list.is_empty());
}

#[test]
fn a_bear_trap_snaps_once_and_holds() {
    let cfg = cfg();
    let mut g = Gadgets::default();
    g.activate("trap", cfg.kinds.get("trap").unwrap(), Vec3::ZERO, 0.0);
    let target = [GadgetTarget { id: 7, position: Vec3::new(0.5, 0.0, 0.0) }];
    let first = g.tick(&cfg, 0.1, &target);
    let snaps: Vec<(u64, f32)> = first
        .iter()
        .filter_map(|e| match e {
            GadgetEvent::TrapSnap {
                zombie,
                hold_seconds,
                ..
            } => Some((*zombie, *hold_seconds)),
            _ => None,
        })
        .collect();
    assert_eq!(snaps, vec![(7, 1.0)]);
    // Still in the trap: no second snap, just the hold counting down.
    let second = g.tick(&cfg, 0.5, &target);
    assert!(!second.iter().any(|e| matches!(e, GadgetEvent::TrapSnap { .. })));
    assert_eq!(g.list.len(), 1);
    let last = g.tick(&cfg, 0.6, &target);
    assert!(last.iter().any(|e| matches!(e, GadgetEvent::Done { .. })));
    assert!(g.list.is_empty());
}

#[test]
fn c4_waits_for_the_detonator_and_blasts_wide() {
    let cfg = cfg();
    let mut g = Gadgets::default();
    g.activate("c4", cfg.kinds.get("c4").unwrap(), Vec3::new(2.0, 0.0, 0.0), 0.0);
    assert!(g.has_c4());
    // Nothing happens on its own.
    let idle = g.tick(&cfg, 5.0, &[]);
    assert!(!idle.iter().any(|e| matches!(e, GadgetEvent::Explosion { .. })));
    let events = g.detonate_all(&cfg);
    let Some(GadgetEvent::Explosion { radius, .. }) = events.iter().find(|e| matches!(e, GadgetEvent::Explosion { .. })) else {
        panic!("no explosion: {events:?}");
    };
    assert!(*radius > crate::grenade::GrenadeConfig::default().blast_radius);
    assert!(g.list.is_empty());
}

#[test]
fn a_thrown_gadget_lands_when_its_fuse_ends() {
    let cfg = cfg();
    let mut g = Gadgets::default();
    g.throw(
        "smoke",
        ActiveGrenade {
            position: Vec3::new(0.0, 2.0, 0.0),
            velocity: Vec3::ZERO,
            fuse_remaining: 0.2,
            bounced: false,
        },
    );
    let landed = g.step_throws(&cfg, 0.25, |_, _, _| None);
    assert_eq!(landed.len(), 1);
    assert_eq!(landed[0].0, "smoke");
    assert_eq!(g.list.len(), 1);
    assert!(g.flying.is_empty());
}

#[test]
fn placed_gadgets_survive_a_save_round_trip() {
    let cfg = cfg();
    let mut g = Gadgets::default();
    g.activate("smoke", cfg.kinds.get("smoke").unwrap(), Vec3::new(1.0, 2.0, 3.0), 0.4);
    g.activate("c4", cfg.kinds.get("c4").unwrap(), Vec3::new(4.0, 0.0, 5.0), 0.0);
    let save = g.to_save();
    let mut loaded = Gadgets::default();
    loaded.load_save(&save);
    assert_eq!(loaded.list.len(), 2);
    assert_eq!(loaded.list[0].kind, "smoke");
    assert_eq!(loaded.list[0].effect, GadgetEffect::Smoke);
    assert_eq!(loaded.list[0].radius_m, 5.0);
    assert_eq!(loaded.list[1].kind, "c4");
    assert_eq!(loaded.list[1].effect, GadgetEffect::C4);
}
