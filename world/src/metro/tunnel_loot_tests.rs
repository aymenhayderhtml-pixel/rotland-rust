//! Unit tests for `tunnel_loot.rs` (R46b tunnel crates and their loot tables).

use std::collections::HashSet;

use glam::Vec2;

use crate::metro::tunnel::{in_room, tunnel_contains_underground};
use crate::metro::tunnel_loot::{SERVICE_TABLE, WRECK_TABLE, tunnel_loot};
use crate::metro::tunnel_path::{locate, runs};
use crate::metro::tunnel_tests::built;

fn repo_json(rel: &str) -> serde_json::Value {
    let text = std::fs::read_to_string(paths::repo_path(rel)).expect("repo json reads");
    serde_json::from_str(&text).expect("repo json parses")
}

#[test]
fn each_tunnel_has_its_service_and_wreck_crates() {
    let (_, tunnels) = built();
    assert_eq!(tunnels.len(), 2);
    for t in &tunnels {
        let loot = tunnel_loot(t);
        let service = loot.iter().filter(|s| s.table.as_deref() == Some(SERVICE_TABLE)).count();
        let wreck = loot.iter().filter(|s| s.table.as_deref() == Some(WRECK_TABLE)).count();
        assert_eq!(service as u32, t.data.crate_counts.service, "{} service crates", t.id);
        assert_eq!(wreck as u32, t.data.crate_counts.wreck, "{} wreck crates", t.id);
    }
}

#[test]
fn crate_ids_are_unique_and_named_per_tunnel() {
    let (_, tunnels) = built();
    let mut seen = HashSet::new();
    for t in &tunnels {
        for s in tunnel_loot(t) {
            assert!(s.crate_id.starts_with(&format!("tunnel_{}_", t.id)), "{}", s.crate_id);
            assert!(seen.insert(s.crate_id.clone()), "duplicate crate id {}", s.crate_id);
        }
    }
}

#[test]
fn tables_exist_and_their_items_are_real() {
    let loot = repo_json("data/loot_tables.json");
    let items = repo_json("data/items.json");
    for table in [SERVICE_TABLE, WRECK_TABLE] {
        let entries = loot[table]["entries"].as_array().unwrap_or_else(|| panic!("{table} has entries"));
        assert!(!entries.is_empty(), "{table} is not empty");
        for e in entries {
            let id = e["id"].as_str().expect("entry id");
            assert!(items.get(id).is_some(), "{table} item {id} exists in items.json");
        }
    }
}

#[test]
fn every_crate_is_inside_its_tunnel_bore_or_room() {
    let (_, tunnels) = built();
    for t in &tunnels {
        for s in tunnel_loot(t) {
            assert!(
                tunnel_contains_underground(t, s.position),
                "{} at {:?} is outside the tunnel",
                s.crate_id,
                s.position
            );
        }
    }
}

#[test]
fn service_crates_are_in_the_room_and_wreck_crates_on_the_car_top() {
    let (_, tunnels) = built();
    for t in &tunnels {
        let rs = runs(&t.centreline);
        for s in tunnel_loot(t) {
            let at = Vec2::new(s.position.x, s.position.z);
            let (along, lat) = locate(&rs, at).expect("crate lies on the tunnel");
            if s.table.as_deref() == Some(SERVICE_TABLE) {
                assert!(in_room(t, along, lat), "{} is in the service room", s.crate_id);
            } else {
                assert!(!in_room(t, along, lat), "{} is not in the room", s.crate_id);
                let top = t.centreline[0].y + t.subway.sizes.car_height_m;
                assert!((s.position.y - top).abs() < 0.01, "{} sits on the car top", s.crate_id);
            }
        }
    }
}
