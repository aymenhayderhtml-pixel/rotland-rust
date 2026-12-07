//! dogs care tests.

use crate::dogs_tests_common::*;

#[test]
fn test_feeding_removes_food_and_restores_health() {
    let mut dogs = Dogs::new(DogConfigData::default());
    let dog_id = dogs.spawn_dog(
        Vec3::ZERO,
        80.0,
        DogMode::Follow,
        "Rex",
        1,
        DogGrowth::NO_START,
    );

    // Damage dog health
    let dog = dogs.dog_mut().unwrap();
    dog.health_mut().take_damage(DamageInfo::new(50.0));
    assert_eq!(dog.health().current(), 30.0);

    // Prepare player inventory with 1 raw_meat
    let mut bag = Inventory::with_capacity(10, 20.0);
    let left = bag.add("raw_meat", 1);
    assert_eq!(left, 0);
    assert!(bag.has("raw_meat", 1));

    // Feed dog
    let res = dogs.feed(dog_id, &mut bag);
    assert!(res.is_ok(), "Feeding should succeed");
    assert_eq!(res.unwrap(), "Fed Rex.");

    // Verify raw_meat removed from bag
    assert!(!bag.has("raw_meat", 1), "Meat should be consumed from inventory");

    // Verify health increased by feedHeal (30.0) -> 30 + 30 = 60
    let dog = dogs.dog().unwrap();
    assert_eq!(dog.health().current(), 60.0);
}

#[test]
fn test_growth_puppy_to_adult() {
    let cfg = DogConfigData::default();
    assert_eq!(cfg.puppy_scale, 0.8);
    assert_eq!(cfg.grow_days, 1.0);

    // Born at hour 0.0
    let start_hours = 0.0;

    // At birth: scale is 0.8
    let s0 = DogGrowth::scale(0.0, start_hours, &cfg);
    assert!((s0 - 0.8).abs() < 1e-5);

    // Halfway (12 hours): scale is 0.8 + 0.2 * 0.5 = 0.9
    let s12 = DogGrowth::scale(12.0, start_hours, &cfg);
    assert!((s12 - 0.9).abs() < 1e-5);

    // After 1 full day (24 hours): scale is 1.0
    let s24 = DogGrowth::scale(24.0, start_hours, &cfg);
    assert!((s24 - 1.0).abs() < 1e-5);

    // Further in time: clamped to 1.0
    let s48 = DogGrowth::scale(48.0, start_hours, &cfg);
    assert!((s48 - 1.0).abs() < 1e-5);

    // Adult dog (start = -1.0)
    let s_adult = DogGrowth::scale(100.0, DogGrowth::NO_START, &cfg);
    assert!((s_adult - 1.0).abs() < 1e-5);
}
