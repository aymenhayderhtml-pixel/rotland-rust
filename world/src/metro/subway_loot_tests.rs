//! Unit tests for `subway_loot.rs` (R46a station crates).

use std::collections::HashSet;

use glam::Vec2;

use crate::metro::config::MetroConfig;
use crate::metro::layout::MetroLayout;
use crate::metro::place::MetroSite;
use crate::metro::subway::{SubwayStation, subway_stations};
use crate::metro::subway_loot::{facing_yaw, station_loot};

const TEST_GROUND_Y: f32 = 12.0;

fn stations() -> Vec<SubwayStation> {
    let cfg = MetroConfig::load_from_file(paths::repo_path("data/metro.json"))
        .expect("data/metro.json must load");
    let site = MetroSite {
        key: cfg.key.clone(),
        name: cfg.name.clone(),
        center: Vec2::new(6000.0, 0.0),
        yaw: 0.3,
        half_size: cfg.size_blocks as f32 * cfg.block_size * 0.5,
        ground_y: TEST_GROUND_Y,
    };
    subway_stations(&MetroLayout::generate(site, &cfg))
}

fn loot_tables() -> serde_json::Value {
    let text = std::fs::read_to_string(paths::repo_path("data/loot_tables.json"))
        .expect("data/loot_tables.json must read");
    serde_json::from_str(&text).expect("data/loot_tables.json must parse")
}

fn count_table(spots: &[crate::loot::LootSpot], table: &str) -> usize {
    spots.iter().filter(|s| s.table.as_deref() == Some(table)).count()
}

#[test]
fn each_station_has_seven_crates_in_the_right_rooms() {
    let stations = stations();
    assert_eq!(stations.len(), 3);
    for st in &stations {
        let spots = station_loot(st);
        assert_eq!(spots.len(), 7, "station {}", st.id);
        assert_eq!(count_table(&spots, "metro_subway_hall"), 2, "hall of {}", st.id);
        assert_eq!(count_table(&spots, "metro_subway_platform"), 2, "platform of {}", st.id);
        assert_eq!(count_table(&spots, "metro_subway_train"), 3, "train of {}", st.id);
    }
}

#[test]
fn crate_ids_follow_the_pattern_and_are_unique() {
    let stations = stations();
    let mut seen = HashSet::new();
    for st in &stations {
        for spot in station_loot(st) {
            assert!(spot.crate_id.starts_with(&format!("subway_{}_", st.id)));
            assert!(seen.insert(spot.crate_id.clone()), "duplicate {}", spot.crate_id);
        }
    }
    assert!(seen.contains("subway_centre_hall_1"));
    assert!(seen.contains("subway_east_train_3"));
    assert_eq!(seen.len(), 21);
}

#[test]
fn every_loot_table_name_exists_in_loot_tables_json() {
    let tables = loot_tables();
    for st in &stations() {
        for spot in station_loot(st) {
            let name = spot.table.expect("subway crates name their table");
            assert!(tables.get(&name).is_some(), "missing loot table {name}");
        }
    }
}

#[test]
fn crates_sit_inside_the_station_footprint_on_their_floor() {
    for st in &stations() {
        for spot in station_loot(st) {
            let p = Vec2::new(spot.position.x, spot.position.z);
            assert!(
                p.cmpge(st.footprint_min).all() && p.cmple(st.footprint_max).all(),
                "{} is outside the footprint of {}",
                spot.crate_id,
                st.id
            );
            let floor = if spot.table.as_deref() == Some("metro_subway_hall") {
                st.hall_floor_y
            } else {
                st.platform_floor_y
            };
            assert!((spot.position.y - floor).abs() < 1e-4, "{} floor", spot.crate_id);
        }
    }
}

#[test]
fn crates_face_the_room_centre() {
    let st = &stations()[0];
    let hall: Vec<_> = station_loot(st)
        .into_iter()
        .filter(|s| s.table.as_deref() == Some("metro_subway_hall"))
        .collect();
    for spot in hall {
        let p = Vec2::new(spot.position.x, spot.position.z);
        let to_centre = (st.hall_centre - p).normalize();
        let forward = Vec2::new(-spot.yaw.sin(), -spot.yaw.cos());
        assert!(forward.dot(to_centre) > 0.999, "{} does not face the hall", spot.crate_id);
    }
}

#[test]
fn facing_yaw_is_zero_for_the_same_point_and_matches_godot_forward() {
    assert_eq!(facing_yaw(Vec2::ZERO, Vec2::ZERO), 0.0);
    // Facing +X (east) is yaw -PI/2 (AGENTS.md rule 7).
    let yaw = facing_yaw(Vec2::ZERO, Vec2::new(5.0, 0.0));
    assert!((yaw + std::f32::consts::FRAC_PI_2).abs() < 1e-5);
}
