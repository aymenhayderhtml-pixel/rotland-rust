//! Unit tests for `subway_zombies.rs` (R46a sleeping groups, matched to `data/poi.json`).

use glam::Vec2;

use crate::metro::config::MetroConfig;
use crate::metro::layout::MetroLayout;
use crate::metro::place::MetroSite;
use crate::metro::subway::{SubwayStation, subway_stations};
use crate::metro::subway_zombies::station_zombie_groups;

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

/// The POI entry with this id in `data/poi.json`, if any.
fn poi_entry(id: &str) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(paths::repo_path("data/poi.json")).expect("poi.json reads");
    let doc: serde_json::Value = serde_json::from_str(&text).expect("poi.json parses");
    doc["buildings"]
        .as_array()
        .expect("buildings array")
        .iter()
        .find(|b| b["id"] == id)
        .cloned()
}

fn range(entry: &serde_json::Value) -> (i64, i64) {
    let z = entry["zombies"].as_array().expect("zombies range");
    (z[0].as_i64().unwrap(), z[1].as_i64().unwrap())
}

#[test]
fn each_station_has_three_groups_hall_platform_and_train() {
    for st in &stations() {
        let groups = station_zombie_groups(st);
        let ids: Vec<&str> = groups.iter().map(|g| g.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                format!("metro_subway_hall_{}", st.id),
                format!("metro_subway_platform_{}", st.id),
                format!("metro_subway_train_{}", st.id),
            ]
        );
    }
}

#[test]
fn group_ids_match_poi_entries_with_the_right_counts_and_wake_height() {
    let expected: [(&str, i64, i64); 3] = [("hall", 2, 3), ("platform", 2, 4), ("train", 1, 2)];
    for st in &stations() {
        for g in station_zombie_groups(st) {
            let room = g.id.split('_').nth(2).expect("room in id");
            let entry = poi_entry(&g.id).unwrap_or_else(|| panic!("no poi.json entry {}", g.id));
            let (lo, hi) = range(&entry);
            let (_, want_lo, want_hi) = *expected.iter().find(|e| e.0 == room).unwrap();
            assert_eq!((lo, hi), (want_lo, want_hi), "counts of {}", g.id);
            assert_eq!(entry["wakeHeightM"].as_f64(), Some(3.0), "wake height of {}", g.id);
            assert_eq!(entry["lootTable"].as_str(), Some(""), "loot comes from crates");
        }
    }
}

#[test]
fn groups_stand_on_their_room_floor_inside_the_footprint() {
    for st in &stations() {
        let groups = station_zombie_groups(st);
        assert!((groups[0].position.y - st.hall_floor_y).abs() < 1e-4);
        assert!((groups[1].position.y - st.platform_floor_y).abs() < 1e-4);
        assert!((groups[2].position.y - st.platform_floor_y).abs() < 1e-4);
        for g in &groups {
            let p = Vec2::new(g.position.x, g.position.z);
            assert!(
                p.cmpge(st.footprint_min).all() && p.cmple(st.footprint_max).all(),
                "{} is outside the footprint",
                g.id
            );
        }
    }
}

#[test]
fn poi_entries_for_the_subway_exist_for_every_station() {
    for st in &stations() {
        for room in ["hall", "platform", "train"] {
            let id = format!("metro_subway_{room}_{}", st.id);
            assert!(poi_entry(&id).is_some(), "missing poi.json entry {id}");
        }
    }
}
