use crate::metro_spawn::{MetroSpawnConfig, MetroZone, metro_profile, metro_profile_near_park};
use crate::spawner_config::SpawnConfig;

fn real_metro() -> MetroSpawnConfig {
    let cfg = SpawnConfig::load_default().expect("data/spawning.json should load");
    cfg.metro.expect("metro block should exist")
}

const ZONES: [MetroZone; 3] = [MetroZone::Edge, MetroZone::Midtown, MetroZone::Core];

#[test]
fn park_calm_block_loads_from_real_file() {
    let metro = real_metro();
    let calm = metro.park_calm.as_ref().expect("metro.parkCalm must load");
    // data: spawning.json metro.parkCalm
    assert_eq!(calm.density_mult, 0.4);
    assert_eq!(calm.special_bonus, -0.05);
}

#[test]
fn inside_park_density_is_calm_for_every_zone_and_time() {
    let metro = real_metro();
    let calm = metro.park_calm.clone().expect("park calm");
    for zone in ZONES {
        for is_night in [false, true] {
            let street = metro_profile(&metro, zone, is_night);
            let park = metro_profile_near_park(&metro, zone, is_night, true);
            assert!(
                (park.density - street.density * calm.density_mult).abs() < 1e-6,
                "{zone:?} night={is_night}: park density {} vs street {}",
                park.density,
                street.density
            );
        }
    }
}

#[test]
fn outside_park_is_the_street_profile() {
    let metro = real_metro();
    for zone in ZONES {
        for is_night in [false, true] {
            assert_eq!(
                metro_profile_near_park(&metro, zone, is_night, false),
                metro_profile(&metro, zone, is_night)
            );
        }
    }
}

#[test]
fn inside_park_cap_is_scaled_and_specials_never_negative() {
    let metro = real_metro();
    let calm = metro.park_calm.clone().expect("park calm");
    for zone in ZONES {
        for is_night in [false, true] {
            let street = metro_profile(&metro, zone, is_night);
            let park = metro_profile_near_park(&metro, zone, is_night, true);
            let expected = (street.max_active as f32 * calm.density_mult).round() as u32;
            assert_eq!(park.max_active, expected, "{zone:?} night={is_night}");
            assert!(park.special_chance_bonus >= 0.0, "{zone:?} night={is_night}");
        }
    }
}

#[test]
fn park_without_calm_block_keeps_the_street_profile() {
    let raw = std::fs::read_to_string(paths::repo_path("data/spawning.json")).expect("read");
    let mut root: serde_json::Value = serde_json::from_str(&raw).expect("parse");
    root["metro"]
        .as_object_mut()
        .expect("metro object")
        .remove("parkCalm");
    let stripped = SpawnConfig::from_json(&root.to_string()).expect("spawning without parkCalm loads");
    let metro = stripped.metro.expect("metro block");
    assert!(metro.park_calm.is_none());
    for zone in ZONES {
        assert_eq!(
            metro_profile_near_park(&metro, zone, false, true),
            metro_profile(&metro, zone, false)
        );
    }
}

#[test]
fn near_place_numbers_are_unchanged() {
    let metro = real_metro();
    let danger = metro.place_danger.as_ref().expect("placeDanger");
    assert_eq!(danger.density_mult, 1.6);
    assert_eq!(danger.special_bonus, 0.08);
}
