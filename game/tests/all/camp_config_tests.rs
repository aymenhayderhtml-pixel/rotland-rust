//! camp config tests.

use crate::camp_tests_common::*;

#[test]
fn camp_life_config_loads_and_validates_repo_file() {
    let mut compared = 0;
    let data = CampLifeConfig::load_default().expect("data/camp_life.json must load");

    assert_eq!(data.resident_count, 6);
    compared += 1;

    assert!((data.walk_speed - 1.2).abs() < 1e-4);
    assert!((data.idle_min_seconds - 3.0).abs() < 1e-4);
    assert!((data.idle_max_seconds - 8.0).abs() < 1e-4);
    assert!((data.chat_range - 15.0).abs() < 1e-4);
    assert!((data.greet_range - 4.0).abs() < 1e-4);
    assert!((data.bubble_range - 12.0).abs() < 1e-4);
    assert!((data.far_range - 60.0).abs() < 1e-4);
    assert!((data.fire_hour_from - 19.0).abs() < 1e-4);
    assert!((data.fire_hour_to - 6.0).abs() < 1e-4);
    assert_eq!(data.fire_seats, 4);
    assert_eq!(data.wander_points.len(), 13);
    assert_eq!(data.bed_points.len(), 3);
    assert_eq!(data.carry_spots.len(), 2);
    assert_eq!(data.chat_lines.len(), 30);
    compared += 14;

    assert!(data.validate().is_ok());
    compared += 1;

    let settlements_path = paths::repo_path("data/settlements.json");
    let settlements_cfg = SettlementConfig::load_from_file(&settlements_path)
        .expect("data/settlements.json must load");
    assert_eq!(settlements_cfg.guard_range, 40.0);
    assert_eq!(settlements_cfg.guard_damage, 60.0);
    assert_eq!(settlements_cfg.safe_zone_half, 17.5);
    compared += 3;

    println!("camp_life_config_loads_and_validates_repo_file compared {compared} items");
    assert!(compared > 0);
}
