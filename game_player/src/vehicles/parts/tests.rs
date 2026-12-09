//! Unit tests for vehicle parts, their effects and salvage.

use game_core::items::Inventory;

use super::config::VehiclePartsConfig;
use super::effects::drive_effects_with;
use super::salvage::{SalvageHold, SalvageTick, salvage_loot, salvage_seconds};
use super::state::{PartKind, VehicleParts};

fn cfg() -> VehiclePartsConfig {
    VehiclePartsConfig::default()
}

#[test]
fn config_matches_data_file() {
    let from_data = VehiclePartsConfig::from_repo().expect("data/vehicle_parts.json must load");
    assert_eq!(
        from_data,
        cfg(),
        "the JSON and the code defaults must agree"
    );
}

#[test]
fn part_ids_round_trip() {
    for kind in PartKind::ALL {
        assert_eq!(PartKind::from_id(kind.id()), Some(kind));
        assert_eq!(
            kind.index(),
            PartKind::ALL.iter().position(|k| *k == kind).unwrap()
        );
    }
    assert_eq!(PartKind::from_id("warp_drive"), None);
}

#[test]
fn parts_start_full_and_replace_only_worn_ones() {
    let mut parts = VehicleParts::new();
    assert_eq!(parts.average(), 1.0);
    assert!(
        !parts.replace(PartKind::Engine),
        "a full part is not replaced"
    );

    parts.set(PartKind::Engine, 0.2);
    assert!(parts.replace(PartKind::Engine));
    assert_eq!(parts.get(PartKind::Engine), 1.0);
    assert_eq!(parts.worst(), 1.0);
}

#[test]
fn statuses_flag_worn_parts() {
    let parts = VehicleParts::from_values([1.0, 0.5, 1.0, 1.0, 1.0]);
    let statuses = parts.statuses();
    let battery = statuses
        .iter()
        .find(|s| s.kind == PartKind::Battery)
        .expect("battery row");
    assert!(battery.needs_work(), "a half battery is worth replacing");
    let engine = statuses
        .iter()
        .find(|s| s.kind == PartKind::Engine)
        .expect("engine row");
    assert!(!engine.needs_work(), "a full part needs no work");
}

#[test]
fn damage_spread_wears_chassis_and_one_more_part() {
    let mut parts = VehicleParts::new();
    parts.damage_spread(0.5);

    let lost: f32 = PartKind::ALL
        .into_iter()
        .map(|kind| 1.0 - parts.get(kind))
        .sum();
    assert!(
        (lost - 0.5).abs() < 1e-5,
        "the whole hit is spread, got {lost} lost"
    );
    assert!(
        parts.get(PartKind::Chassis) < 1.0,
        "the chassis always takes a share"
    );
    let worn_others = PartKind::ALL
        .into_iter()
        .filter(|kind| *kind != PartKind::Chassis && parts.get(*kind) < 1.0)
        .count();
    assert_eq!(worn_others, 1, "exactly one other part wears per hit");
}

#[test]
fn save_round_trip() {
    let mut parts = VehicleParts::new();
    parts.set(PartKind::Engine, 0.4);
    parts.set(PartKind::Tires, 0.0);
    let saved = parts.to_save();

    let mut loaded = VehicleParts::new();
    loaded.from_save(&saved);
    assert_eq!(loaded, parts);

    // An old save without the key keeps every part like new.
    let mut old = VehicleParts::new();
    old.from_save(&serde_json::json!({}));
    assert_eq!(old, VehicleParts::new());
}

#[test]
fn effects_follow_each_part() {
    let cfg = cfg();
    let healthy = VehicleParts::new();
    assert!(!drive_effects_with(&healthy, &cfg).is_impaired());

    // Dead battery: no start.
    let dead_battery = VehicleParts::from_values([1.0, 0.0, 1.0, 1.0, 1.0]);
    let e = drive_effects_with(&dead_battery, &cfg);
    assert!(!e.can_start);
    assert!(e.is_impaired());

    // Weak engine: slower and may stall.
    let weak_engine = VehicleParts::from_values([0.0, 1.0, 1.0, 1.0, 1.0]);
    let e = drive_effects_with(&weak_engine, &cfg);
    assert!((e.accel_mul - cfg.engine.min_speed_mul).abs() < 1e-5);
    assert!(e.stall_chance_per_sec > 0.0);

    // Flat tires: less grip.
    let flat_tires = VehicleParts::from_values([1.0, 1.0, 0.0, 1.0, 1.0]);
    assert!((drive_effects_with(&flat_tires, &cfg).grip_mul - cfg.tires.min_grip_mul).abs() < 1e-5);

    // Damaged tank: leaks.
    let bad_tank = VehicleParts::from_values([1.0, 1.0, 1.0, 0.0, 1.0]);
    let leak = drive_effects_with(&bad_tank, &cfg).fuel_leak_lps;
    assert!((leak - cfg.fuel_tank.max_leak_litres_per_sec).abs() < 1e-5);

    // Bent chassis: slower even with a good engine.
    let bent = VehicleParts::from_values([1.0, 1.0, 1.0, 1.0, 0.0]);
    assert!(
        (drive_effects_with(&bent, &cfg).top_speed_mul - cfg.chassis.min_speed_mul).abs() < 1e-5
    );
}

#[test]
fn using_part_items_replaces_or_patches() {
    let mut inv = Inventory::new();
    inv.add("car_battery", 1);
    let mut parts = VehicleParts::new();
    parts.set(PartKind::Battery, 0.0);

    let done = parts
        .use_item(PartKind::Battery, &mut inv)
        .expect("battery used");
    assert_eq!(done.item, "car_battery");
    assert_eq!(parts.get(PartKind::Battery), 1.0);
    assert!(!inv.has("car_battery", 1));
    assert!(
        parts.use_item(PartKind::Battery, &mut inv).is_none(),
        "a full part takes nothing"
    );

    // The spark plug only patches the engine.
    let mut inv = Inventory::new();
    inv.add("spark_plug", 1);
    parts.set(PartKind::Engine, 0.2);
    let patch = parts
        .use_item(PartKind::Engine, &mut inv)
        .expect("spark plug used");
    assert_eq!(patch.item, "spark_plug");
    assert!((patch.restored - cfg().engine.patch_amount).abs() < 1e-5);
    assert!(parts.get(PartKind::Engine) < 1.0);
}

#[test]
fn car_health_damage_wears_parts_and_saves_them() {
    use crate::vehicles::health::CarHealth;

    let mut hull = CarHealth::new(100.0);
    assert_eq!(hull.parts().average(), 1.0);
    hull.damage(50.0);
    assert!(hull.parts().average() < 1.0, "a hit also wears the parts");

    let saved = hull.parts_to_save();
    let mut restored = CarHealth::new(100.0);
    restored.parts_from_save(&saved);
    assert_eq!(restored.parts(), hull.parts());
}

#[test]
fn mechanics_skill_speeds_salvage() {
    let cfg = cfg();
    let slow = salvage_seconds(&cfg, 0);
    let fast = salvage_seconds(&cfg, 10);
    assert_eq!(slow, cfg.salvage.base_seconds);
    assert!(fast < slow, "{fast} should be under {slow}");
    assert_eq!(
        salvage_seconds(&cfg, 1000),
        cfg.salvage.base_seconds * (1.0 - cfg.salvage.max_speedup),
        "the speedup is capped"
    );
}

#[test]
fn salvage_loot_is_deterministic() {
    let cfg = cfg();
    let a = salvage_loot(7, "car_poi_12", &cfg);
    let b = salvage_loot(7, "car_poi_12", &cfg);
    assert_eq!(a, b);
    assert!(a.iter().all(|drop| drop.count > 0), "no empty drops");
}

#[test]
fn salvage_hold_completes_and_cancels() {
    let mut hold = SalvageHold::new("car_1");
    assert_eq!(hold.tick(0.5, true, 2.0), SalvageTick::Held(0.25));
    assert_eq!(hold.progress(2.0), 0.25);
    assert_eq!(hold.tick(1.5, true, 2.0), SalvageTick::Completed);
    assert_eq!(hold.tick(0.0, false, 2.0), SalvageTick::Cancelled);
    assert_eq!(hold.tick(0.0, false, 2.0), SalvageTick::Idle);
    assert_eq!(hold.elapsed(), 0.0);
}
