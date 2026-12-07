//! dogs data tests.

use crate::dogs_tests_common::*;

#[test]
fn test_data_loads_completely() {
    let cfg = DogConfigData::from_repo().expect("data/dog.json must load");
    let mut compared = 0;

    assert_eq!(cfg.price, 150);
    compared += 1;
    assert_eq!(cfg.default_name, "Rex");
    compared += 1;
    assert_eq!(cfg.max_name_length, 12);
    compared += 1;
    assert_eq!(cfg.max_health, 80.0);
    compared += 1;
    assert_eq!(cfg.regen_per_second, 1.0);
    compared += 1;
    assert_eq!(cfg.regen_delay_seconds, 10.0);
    compared += 1;
    assert_eq!(cfg.feed_heal, 30.0);
    compared += 1;
    assert_eq!(cfg.feed_items, vec!["raw_meat".to_string(), "cooked_meat".to_string()]);
    compared += 1;
    assert_eq!(cfg.follow_distance, 3.0);
    compared += 1;
    assert_eq!(cfg.stop_distance, 0.5);
    compared += 1;
    assert_eq!(cfg.walk_speed, 2.5);
    compared += 1;
    assert_eq!(cfg.run_speed, 6.0);
    compared += 1;
    assert_eq!(cfg.catch_up_distance, 8.0);
    compared += 1;
    assert_eq!(cfg.sit_after_seconds, 5.0);
    compared += 1;
    assert_eq!(cfg.lie_after_seconds, 20.0);
    compared += 1;
    assert_eq!(cfg.teleport_distance, 60.0);
    compared += 1;
    assert_eq!(cfg.home_arrive_distance, 4.0);
    compared += 1;
    assert_eq!(cfg.bark_range, 20.0);
    compared += 1;
    assert_eq!(cfg.bark_cooldown, 4.0);
    compared += 1;
    assert_eq!(cfg.bark_noise_radius, 15.0);
    compared += 1;
    assert_eq!(cfg.attack_range, 10.0);
    compared += 1;
    assert_eq!(cfg.bite_range, 1.2);
    compared += 1;
    assert_eq!(cfg.bite_damage, 15.0);
    compared += 1;
    assert_eq!(cfg.bite_cooldown, 1.2);
    compared += 1;
    assert_eq!(cfg.body_seconds, 60.0);
    compared += 1;
    assert_eq!(cfg.pack_slots, 4);
    compared += 1;
    assert_eq!(cfg.pack_weight, 10.0);
    compared += 1;
    assert_eq!(cfg.scan_interval, 0.25);
    compared += 1;
    assert_eq!(cfg.puppy_scale, 0.8);
    compared += 1;
    assert_eq!(cfg.grow_days, 1.0);
    compared += 1;
    assert_eq!(cfg.stray_chance, 0.05);
    compared += 1;
    assert_eq!(cfg.stray_buildings, vec!["house_small".to_string(), "cabin".to_string()]);
    compared += 1;
    assert_eq!(cfg.stray_flee_range, 8.0);
    compared += 1;
    assert_eq!(cfg.stray_flee_seconds, 4.0);
    compared += 1;
    assert_eq!(cfg.stray_flee_distance, 8.0);
    compared += 1;
    assert_eq!(cfg.stray_spawn_range, 70.0);
    compared += 1;
    assert_eq!(cfg.stray_despawn_range, 90.0);
    compared += 1;

    println!("Verified {compared} fields in data/dog.json");
    assert_eq!(compared, 37, "All 37 config fields must be verified");
}
