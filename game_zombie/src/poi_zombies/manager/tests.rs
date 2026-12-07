//! Tests for POI zombie spawning, wake height, despawn and stairwell kinds.

use super::*;
use super::super::types::PoiZombieSite;
use glam::Vec3;

/// A tiny host config with one building that names its zombie looks (like the R42 places).
fn config_with_models() -> PoiConfigData {
    PoiConfig::from_json(
        r#"{ "buildings": [
            { "id": "police_house", "lot": [40.0, 40.0], "chancePerChunk": 0.0,
              "minFlatness": 0.9, "minDistanceFromSpawn": 0.0, "zombies": [6, 6],
              "zombieModels": ["zombie_police", "zombie_soldier"] },
            { "id": "plain_house", "lot": [20.0, 20.0], "chancePerChunk": 0.0,
              "minFlatness": 0.9, "minDistanceFromSpawn": 0.0, "zombies": [4, 4] }
        ] }"#,
    )
    .expect("host config with zombieModels must parse")
}

fn site(poi_id: &str, building_id: &str, at: Vec3) -> PoiZombieSite {
    PoiZombieSite::new(
        poi_id,
        building_id,
        at,
        0.0,
        vec![Vec3::new(1.0, 0.0, 0.0), Vec3::new(-1.0, 0.0, 0.0)],
    )
}

#[test]
fn spawn_models_come_from_the_building_list() {
    let mut manager = PoiZombies::with_config(7, config_with_models());
    let spawns = manager.update(Vec3::new(0.0, 0.0, 5.0), &[site("p1", "police_house", Vec3::ZERO)], 0);
    assert_eq!(spawns.len(), 6);
    let allowed = ["zombie_police", "zombie_soldier"];
    for spawn in &spawns {
        let model = spawn.model.as_deref().expect("a building with zombieModels always names a look");
        assert!(allowed.contains(&model), "{model} is not one of the building's looks");
    }
}

#[test]
fn same_seed_picks_the_same_models() {
    let run = || {
        let mut manager = PoiZombies::with_config(7, config_with_models());
        manager
            .update(Vec3::new(0.0, 0.0, 5.0), &[site("p1", "police_house", Vec3::ZERO)], 0)
            .into_iter()
            .map(|s| (s.kind, s.model))
            .collect::<Vec<_>>()
    };
    assert_eq!(run(), run(), "the manager rng makes the looks deterministic");
}

#[test]
fn building_without_zombie_models_keeps_the_kind_look() {
    let mut manager = PoiZombies::with_config(7, config_with_models());
    let spawns = manager.update(Vec3::new(0.0, 0.0, 5.0), &[site("p2", "plain_house", Vec3::ZERO)], 0);
    assert_eq!(spawns.len(), 4);
    assert!(spawns.iter().all(|s| s.model.is_none()), "no zombieModels means None (the kind's own look)");
}

fn config_with_wake_height() -> PoiConfigData {
    PoiConfig::from_json(
        r#"{ "buildings": [
            { "id": "floor_20", "lot": [24.0, 24.0], "chancePerChunk": 0.0,
              "minFlatness": 0.9, "minDistanceFromSpawn": 0.0, "zombies": [3, 3],
              "wakeHeightM": 3.0 },
            { "id": "flat_only", "lot": [24.0, 24.0], "chancePerChunk": 0.0,
              "minFlatness": 0.9, "minDistanceFromSpawn": 0.0, "zombies": [2, 2] },
            { "id": "tw_stair_flight_z", "lot": [5.0, 7.0], "chancePerChunk": 0.0,
              "minFlatness": 0.9, "minDistanceFromSpawn": 0.0, "zombies": [2, 2],
              "wakeHeightM": 3.0 }
        ] }"#,
    )
    .expect("wakeHeightM test config must parse")
}

#[test]
fn wake_height_blocks_player_below_and_wakes_on_same_floor() {
    let mut manager = PoiZombies::with_config(11, config_with_wake_height());
    let floor = site("tower_f20", "floor_20", Vec3::new(0.0, 30.0, 0.0));

    let below = manager.update(Vec3::new(0.0, 0.0, 5.0), std::slice::from_ref(&floor), 0);
    assert!(below.is_empty(), "player 30 m below must not wake a floor with wakeHeightM 3.0");
    assert!(!manager.is_visited("tower_f20"));

    let on_floor = manager.update(Vec3::new(0.0, 30.0, 5.0), &[floor], 0);
    assert_eq!(on_floor.len(), 3, "player on the same floor must wake it");
    assert!(manager.is_visited("tower_f20"));
}

#[test]
fn zero_wake_height_keeps_flat_only_behaviour() {
    let mut manager = PoiZombies::with_config(11, config_with_wake_height());
    let flat_site = site("old_poi", "flat_only", Vec3::new(0.0, 30.0, 0.0));

    let spawns = manager.update(Vec3::new(0.0, 0.0, 5.0), &[flat_site], 0);
    assert_eq!(spawns.len(), 2, "wake_height_m == 0.0 must keep flat-only wake behaviour");
}

#[test]
fn floor_20_zombies_do_not_despawn_from_lobby_and_killed_stay_dead() {
    let mut manager = PoiZombies::with_config(11, config_with_wake_height());
    let floor = site("tower_f20", "floor_20", Vec3::new(0.0, 80.0, 0.0));

    let spawns = manager.update(Vec3::new(0.0, 80.0, 5.0), std::slice::from_ref(&floor), 0);
    assert_eq!(spawns.len(), 3);
    for (i, _) in spawns.iter().enumerate() {
        manager.on_zombie_spawned("tower_f20", 100 + i as u64);
    }

    // Player returns to the lobby 80 m below: flat distance is < despawn_dist, so none despawn.
    let tracked = vec![
        (100, Vec3::new(1.0, 80.0, 0.0)),
        (101, Vec3::new(-1.0, 80.0, 0.0)),
        (102, Vec3::new(0.0, 80.0, 1.0)),
    ];
    assert!(
        manager.check_despawns(Vec3::new(0.0, 0.0, 5.0), &tracked).is_empty(),
        "zombies on floor 20 must not despawn when player is in the lobby below"
    );

    // Kill one zombie and re-check wake: building stays visited and does not respawn.
    manager.on_zombie_died(100);
    assert_eq!(manager.remaining_zombies("tower_f20"), 2);
    assert!(manager.update(Vec3::new(0.0, 80.0, 5.0), &[floor], 2).is_empty());
}

#[test]
fn stairwell_spawns_only_crawlers_or_walkers_by_day() {
    let mut manager = PoiZombies::with_config(19, config_with_wake_height());
    manager.is_night = false;
    let stair = site("stair_z", "tw_stair_flight_z", Vec3::new(0.0, 10.0, 0.0));

    let spawns = manager.update(Vec3::new(0.0, 10.0, 2.0), &[stair], 0);
    assert_eq!(spawns.len(), 2);
    for s in &spawns {
        assert!(
            s.kind == "crawler" || s.kind == "walker",
            "stairwell daytime spawn must be crawler or walker, got {}",
            s.kind
        );
    }
}
