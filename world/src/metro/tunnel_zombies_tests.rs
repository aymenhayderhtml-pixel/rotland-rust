//! Unit tests for `tunnel_zombies.rs` (R46b sleeping tunnel groups and their POI entries).

use glam::Vec2;

use crate::metro::tunnel::in_room;
use crate::metro::tunnel_path::{locate, runs};
use crate::metro::tunnel_tests::built;
use crate::metro::tunnel_zombies::tunnel_zombie_groups;

/// Every POI id in `data/poi.json` (the file is a map of lists of entries).
fn poi_ids() -> Vec<String> {
    let text = std::fs::read_to_string(paths::repo_path("data/poi.json")).expect("poi.json reads");
    let json: serde_json::Value = serde_json::from_str(&text).expect("poi.json parses");
    json.as_object()
        .expect("poi.json is an object")
        .values()
        .filter_map(|v| v.as_array())
        .flatten()
        .filter_map(|e| e["id"].as_str().map(str::to_string))
        .collect()
}

#[test]
fn three_groups_per_tunnel_with_poi_ids() {
    let (_, tunnels) = built();
    let ids = poi_ids();
    for t in &tunnels {
        let groups = tunnel_zombie_groups(t);
        assert_eq!(groups.len(), t.data.zombie_fractions.len());
        for (i, g) in groups.iter().enumerate() {
            assert_eq!(g.id, format!("metro_tunnel_{}_{}", t.id, i + 1));
            assert!(ids.contains(&g.id), "{} is a POI id in data/poi.json", g.id);
        }
    }
}

#[test]
fn groups_stand_on_the_tunnel_floor() {
    let (_, tunnels) = built();
    for t in &tunnels {
        let floor = t.centreline[0].y;
        for g in tunnel_zombie_groups(t) {
            assert!((g.position.y - floor).abs() < 0.01, "{} stands on the floor", g.id);
        }
    }
}

#[test]
fn spawn_points_are_four_and_inside_the_bore() {
    let (_, tunnels) = built();
    for t in &tunnels {
        let rs = runs(&t.centreline);
        for g in tunnel_zombie_groups(t) {
            assert_eq!(g.spawn_offsets.len(), 4, "{} has 4 spawn points", g.id);
            // The POI manager turns each marker by the group yaw (`Quat::from_rotation_y`).
            let (s, c) = g.yaw.sin_cos();
            for o in &g.spawn_offsets {
                let world = Vec2::new(g.position.x, g.position.z) + Vec2::new(c * o.x + s * o.z, -s * o.x + c * o.z);
                let (_, lat) = locate(&rs, world).expect("spawn point lies on the tunnel");
                assert!(lat.abs() <= 2.5, "{} lateral {lat} inside the bore", g.id);
            }
        }
    }
}

#[test]
fn no_group_sits_on_the_wreck_or_in_the_room() {
    let (_, tunnels) = built();
    for t in &tunnels {
        let rs = runs(&t.centreline);
        let wreck = Vec2::new(t.wreck.centre.x, t.wreck.centre.z);
        for g in tunnel_zombie_groups(t) {
            let at = Vec2::new(g.position.x, g.position.z);
            assert!(at.distance(wreck) > 1.0, "{} is clear of the wreck", g.id);
            let (along, lat) = locate(&rs, at).expect("group lies on the tunnel");
            assert!(!in_room(t, along, lat), "{} is not in the service room", g.id);
        }
    }
}

#[test]
fn six_tunnel_groups_for_the_default_city() {
    let (_, tunnels) = built();
    let groups: usize = tunnels.iter().map(|t| tunnel_zombie_groups(t).len()).sum();
    assert_eq!(groups, 6, "2 tunnels x 3 groups");
}
