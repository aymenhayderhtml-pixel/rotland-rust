//! Unit tests for car armor, its effects and its save round trip.

use game_core::items::Inventory;

use super::config::VehicleArmorConfig;
use super::effects::armor_effects_with;
use super::state::{ArmorKind, VehicleArmor};

fn cfg() -> VehicleArmorConfig {
    VehicleArmorConfig::default()
}

fn fitted(kinds: &[ArmorKind]) -> VehicleArmor {
    let mut armor = VehicleArmor::new();
    for kind in kinds {
        armor.fit(*kind);
    }
    armor
}

#[test]
fn config_matches_data_file() {
    let from_data = VehicleArmorConfig::from_repo().expect("data/vehicle_armor.json must load");
    assert_eq!(
        from_data,
        cfg(),
        "the JSON and the code defaults must agree"
    );
}

#[test]
fn armor_ids_round_trip() {
    for kind in ArmorKind::ALL {
        assert_eq!(ArmorKind::from_id(kind.id()), Some(kind));
        assert_eq!(
            kind.index(),
            ArmorKind::ALL.iter().position(|k| *k == kind).unwrap()
        );
    }
    assert_eq!(ArmorKind::from_id("spoiler"), None);
}

#[test]
fn fitting_uses_one_item_and_never_double_fits() {
    let mut inv = Inventory::new();
    inv.add("armor_bullbar", 2);
    let mut armor = VehicleArmor::new();
    let cfg = cfg();

    assert!(armor.fit_item(ArmorKind::Bullbar, &mut inv, &cfg));
    assert!(armor.is_fitted(ArmorKind::Bullbar));
    assert_eq!(inv.count("armor_bullbar"), 1, "one item was used");
    assert!(
        !armor.fit_item(ArmorKind::Bullbar, &mut inv, &cfg),
        "a fitted piece takes nothing"
    );
    assert_eq!(inv.count("armor_bullbar"), 1);

    // No item in the bag: nothing happens.
    assert!(!armor.fit_item(ArmorKind::Plates, &mut inv, &cfg));
    assert!(!armor.is_fitted(ArmorKind::Plates));

    assert!(armor.remove(ArmorKind::Bullbar));
    assert!(!armor.is_fitted(ArmorKind::Bullbar));
    assert!(!armor.remove(ArmorKind::Bullbar), "already off");
}

#[test]
fn a_bare_car_gets_no_effects() {
    let fx = armor_effects_with(&VehicleArmor::new(), &cfg());
    assert!(!fx.is_armored());
    assert_eq!(fx.max_hp(300.0), 300.0);
    assert_eq!(fx.fuel_capacity(40.0), 40.0);
}

#[test]
fn each_piece_changes_its_own_numbers() {
    let cfg = cfg();

    let bullbar = armor_effects_with(&fitted(&[ArmorKind::Bullbar]), &cfg);
    assert!(bullbar.ram_damage_mul > 1.0, "a bullbar hits harder");
    assert!(bullbar.ram_car_damage_mul < 1.0, "and takes less");

    let cages = armor_effects_with(&fitted(&[ArmorKind::WindowCages]), &cfg);
    assert!(cages.zombie_grab_mul < 0.5, "cages block most grabs");

    let rack = armor_effects_with(&fitted(&[ArmorKind::RoofRack]), &cfg);
    assert_eq!(rack.trunk_slots, 8);
    assert_eq!(rack.trunk_weight_kg, 40.0);
    assert_eq!(rack.fuel_litres, 0.0);

    let tank = armor_effects_with(&fitted(&[ArmorKind::FuelTank]), &cfg);
    assert_eq!(tank.fuel_capacity(40.0), 60.0);

    let plates = armor_effects_with(&fitted(&[ArmorKind::Plates]), &cfg);
    assert_eq!(plates.max_hp(300.0), 450.0);
    assert!(plates.top_speed_mul < 1.0, "plates are heavy");
}

#[test]
fn effects_stack_when_everything_is_fitted() {
    use ArmorKind::*;
    let cfg = cfg();
    let all = fitted(&ArmorKind::ALL);
    let fx = armor_effects_with(&all, &cfg);

    let expected_ram = cfg.upgrade(Bullbar).ram_damage_mul;
    assert!((fx.ram_damage_mul - expected_ram).abs() < 1e-5);
    let expected_speed = cfg.upgrade(Plates).top_speed_mul;
    assert!((fx.top_speed_mul - expected_speed).abs() < 1e-5);
    let expected_hp = cfg.upgrade(Plates).max_hp_mul;
    assert!((fx.max_hp_mul - expected_hp).abs() < 1e-5);
    assert_eq!(fx.trunk_slots, cfg.upgrade(RoofRack).trunk_slots);
    assert_eq!(fx.fuel_litres, cfg.upgrade(FuelTank).fuel_litres);
    assert_eq!(all.fitted_count(), ArmorKind::ALL.len());
}

#[test]
fn save_round_trip() {
    let armor = fitted(&[ArmorKind::Bullbar, ArmorKind::FuelTank]);
    let saved = armor.to_save();
    assert_eq!(saved, serde_json::json!(["bullbar", "extra_fuel_tank"]));

    let mut loaded = VehicleArmor::new();
    loaded.from_save(&saved);
    assert_eq!(loaded, armor);

    // An old save with no armor key keeps the car bare.
    let mut old = VehicleArmor::new();
    old.from_save(&serde_json::json!(null));
    assert_eq!(old, VehicleArmor::new());

    // The object form also reads.
    let mut object = VehicleArmor::new();
    object.from_save(&serde_json::json!({"roof_rack": true, "armor_plates": false}));
    assert!(object.is_fitted(ArmorKind::RoofRack));
    assert!(!object.is_fitted(ArmorKind::Plates));
    assert_eq!(object.fitted_count(), 1);
}
