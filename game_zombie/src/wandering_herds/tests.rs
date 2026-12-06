use glam::{Vec2, Vec3};

use crate::influence::{InfluenceConfig, InfluenceMaps};

use super::config::MegaHerdConfig;
use super::manager::MegaHerdManager;
use super::route::RouteGraph;
use super::state::{MegaHerdSaveState, dir_from_yaw, yaw_from_dir};

fn cfg() -> MegaHerdConfig {
    MegaHerdConfig::load_default().expect("data/mega_herds.json")
}

/// Builds a square ring road connecting four towns around (0, 0) at +/-2000 m, plus a spoke.
fn square_town_graph(c: &MegaHerdConfig) -> RouteGraph {
    let r = 2000.0;
    let north = Vec2::new(0.0, -r);
    let east = Vec2::new(r, 0.0);
    let south = Vec2::new(0.0, r);
    let west = Vec2::new(-r, 0.0);
    let seg = |a: Vec2, b: Vec2| -> Vec<Vec2> {
        (0..=25).map(|i| a.lerp(b, i as f32 / 25.0)).collect()
    };
    let r0 = seg(north, east);
    let r1 = seg(east, south);
    let r2 = seg(south, west);
    let r3 = seg(west, north);
    let spoke = seg(Vec2::new(0.0, -700.0), north);
    let polys: Vec<&[Vec2]> = vec![&r0, &r1, &r2, &r3, &spoke];
    let towns = [north, east, south, west];
    RouteGraph::build(
        &polys,
        &towns,
        c.node_spacing_m,
        c.junction_merge_m,
        Some(Vec2::ZERO),
        c.min_dist_from_camp_m,
    )
}

#[test]
fn data_file_parses_and_rejects_unknown_keys() {
    let c = cfg();
    assert!(c.herd_count >= 2 && c.size_min >= 30 && c.size_max <= 100);
    assert!(c.despawn_radius_m > c.active_radius_m);
    assert!(c.warning_text.contains("{count}") && c.warning_text.contains("{dir}"));
    let bad = include_str!("../../../data/mega_herds.json").replace("\"herdCount\"", "\"herdKount\"");
    assert!(MegaHerdConfig::from_json(&bad).is_err());
}

#[test]
fn herd_moves_while_far_in_coarse_steps() {
    let c = cfg();
    let graph = square_town_graph(&c);
    let mut mgr = MegaHerdManager::new(c.clone(), graph, 42, Vec2::ZERO, Some(Vec2::ZERO), 25.0);
    assert_eq!(mgr.herds().len(), c.herd_count);
    let initial: Vec<Vec2> = mgr.herds().iter().map(|h| h.position).collect();

    // Small dt below coarseStepSeconds does not move far herds yet.
    mgr.step(0.2, Vec2::ZERO, &|_| 0, 60, 0, &|_, _| 0.0);
    for (h, p0) in mgr.herds().iter().zip(&initial) {
        assert_eq!(h.position, *p0, "herd should wait for coarse step");
        assert!(!h.active);
    }

    // Advancing past several coarse steps moves far herds along their routes.
    for _ in 0..20 {
        mgr.step(0.5, Vec2::ZERO, &|_| 0, 60, 0, &|_, _| 0.0);
    }
    let moved = mgr
        .herds()
        .iter()
        .zip(&initial)
        .filter(|(h, p0)| h.position.distance(**p0) > 5.0)
        .count();
    assert_eq!(moved, mgr.herds().len(), "every far herd should move over 10 s");
}

#[test]
fn herd_route_stays_on_the_route() {
    let c = cfg();
    let graph = square_town_graph(&c);
    let mut mgr = MegaHerdManager::new(c.clone(), graph.clone(), 99, Vec2::ZERO, Some(Vec2::ZERO), 25.0);

    // Run 600 seconds of coarse simulation far from the player.
    for _ in 0..600 {
        mgr.step(1.0, Vec2::ZERO, &|_| 0, 60, 0, &|_, _| 0.0);
        for h in mgr.herds() {
            let d = graph.distance_to_route(h.position);
            assert!(
                d <= c.node_spacing_m * 0.6,
                "herd {} drifted {:.1} m off route at {:?}",
                h.id,
                d,
                h.position
            );
        }
    }
}

#[test]
fn spawn_in_and_merge_back_keeps_the_zombie_count() {
    let mut c = cfg();
    c.herd_count = 1;
    c.size_min = 45;
    c.size_max = 45;
    let graph = square_town_graph(&c);
    let mut mgr = MegaHerdManager::new(c.clone(), graph, 7, Vec2::ZERO, Some(Vec2::ZERO), 25.0);
    let herd_pos = mgr.herds()[0].position;
    let herd_id = mgr.herds()[0].id;
    assert_eq!(mgr.herds()[0].total_size(), 45);

    // 1. Player approaches within activeRadiusM: cap allows 30 (60 cap - 30 existing).
    let mut live_count = 0u32;
    let orders = mgr.step(1.0, herd_pos + Vec2::new(50.0, 0.0), &|_| live_count, 60, 30, &|_, _| 0.0);
    assert_eq!(orders.spawns.len(), 1);
    assert_eq!(orders.spawns[0].positions.len(), 30, "respects hardCap room");
    live_count = 30;
    assert!(mgr.herds()[0].active);
    assert_eq!(mgr.herds()[0].spawned_real, 30);
    assert_eq!(mgr.herds()[0].virtual_reserve, 15);
    assert_eq!(mgr.herds()[0].total_size(), 45);

    // 2. Hysteresis band (between activeRadiusM 110 and despawnRadiusM 145): stays active, no pop/spawn.
    let mid_dist = (c.active_radius_m + c.despawn_radius_m) * 0.5;
    let orders = mgr.step(0.1, herd_pos + Vec2::new(mid_dist, 0.0), &|_| live_count, 60, 30, &|_, _| 0.0);
    assert!(orders.despawn_herds.is_empty(), "hysteresis prevents popping");
    assert!(orders.spawns.is_empty(), "no new spawns while backing out into hysteresis band");
    assert!(mgr.herds()[0].active);

    // 3. Player kills 8 real zombies -> live_count drops to 22; total drops from 45 to 37.
    live_count = 22;
    // Player steps far past despawnRadiusM: remaining 22 merge back with the 15 reserve = 37.
    let far_player = herd_pos + Vec2::new(c.despawn_radius_m + 20.0, 0.0);
    let orders = mgr.step(0.1, far_player, &|_| live_count, 60, 22, &|_, _| 0.0);
    assert_eq!(orders.despawn_herds, vec![herd_id]);
    assert!(!mgr.herds()[0].active);
    assert_eq!(mgr.herds()[0].spawned_real, 0);
    assert_eq!(mgr.herds()[0].virtual_reserve, 37);
    assert_eq!(mgr.herds()[0].total_size(), 37);
}

#[test]
fn noise_lure_draws_nearby_herd_and_heat_map_works() {
    let mut c = cfg();
    c.herd_count = 1;
    let graph = square_town_graph(&c);
    let mut mgr = MegaHerdManager::new(c.clone(), graph, 11, Vec2::ZERO, Some(Vec2::ZERO), 25.0);
    let start_pos = mgr.herds()[0].position;

    // 1. Direct loud shot 80 m away lures the herd toward the shot.
    let sound_xz = start_pos + Vec2::new(80.0, 0.0);
    mgr.apply_noises(&[(Vec3::new(sound_xz.x, 0.0, sound_xz.y), 45.0)], None);
    assert!(mgr.herds()[0].is_lured());
    let dist_before = mgr.herds()[0].position.distance(sound_xz);
    for _ in 0..10 {
        mgr.step(1.0, Vec2::ZERO, &|_| 0, 60, 0, &|_, _| 0.0);
    }
    let dist_after = mgr.herds()[0].position.distance(sound_xz);
    assert!(dist_after < dist_before - 5.0, "herd should walk toward noise: {dist_before} -> {dist_after}");

    // 2. R79 noise heat map lures when no direct event is passed.
    let mut c2 = cfg();
    c2.herd_count = 1;
    let graph2 = square_town_graph(&c2);
    let mut mgr2 = MegaHerdManager::new(c2, graph2, 11, Vec2::ZERO, Some(Vec2::ZERO), 25.0);
    let p2 = mgr2.herds()[0].position;
    let inf_cfg = InfluenceConfig::load_default().expect("influence.json");
    let mut inf = InfluenceMaps::new(inf_cfg, Vec3::new(p2.x, 0.0, p2.y));
    inf.on_noise(Vec3::new(p2.x + 30.0, 0.0, p2.y), 35.0);
    mgr2.apply_noises(&[], Some(inf.grid(crate::influence::InfluenceKind::Noise)));
    assert!(mgr2.herds()[0].is_lured(), "R79 noise heat map peak should lure nearby herd");
}

#[test]
fn herd_never_walks_into_camp_safe_zone() {
    let mut c = cfg();
    c.herd_count = 1;
    // Build a road leading straight toward camp (0, 0) from (900, 0).
    let road: Vec<Vec2> = (0..=18).map(|i| Vec2::new(900.0 - i as f32 * 50.0, 0.0)).collect();
    let graph = RouteGraph::build(
        &[&road],
        &[Vec2::new(900.0, 0.0)],
        c.node_spacing_m,
        c.junction_merge_m,
        Some(Vec2::ZERO),
        c.min_dist_from_camp_m,
    );
    let mut mgr = MegaHerdManager::new(c.clone(), graph, 5, Vec2::ZERO, Some(Vec2::ZERO), 25.0);
    let excl = mgr.camp_exclusion_radius();
    assert!(excl >= c.min_dist_from_camp_m);

    // Attempt to lure the herd into camp center (0, 0) and also just inside exclusion.
    mgr.apply_noises(&[(Vec3::ZERO, 80.0)], None);
    assert!(!mgr.herds()[0].is_lured(), "sounds inside camp exclusion do not lure herds in");

    for _ in 0..30 {
        mgr.step(1.0, Vec2::ZERO, &|_| 0, 60, 0, &|_, _| 0.0);
        assert!(
            mgr.herds()[0].position.distance(Vec2::ZERO) >= excl - 1e-3,
            "herd entered camp exclusion: {:?}",
            mgr.herds()[0].position
        );
    }
}

#[test]
fn save_round_trip_and_old_save_default() {
    let c = cfg();
    let graph = square_town_graph(&c);
    let mut mgr = MegaHerdManager::new(c.clone(), graph.clone(), 42, Vec2::ZERO, Some(Vec2::ZERO), 25.0);
    for _ in 0..5 {
        mgr.step(1.0, Vec2::ZERO, &|_| 0, 60, 0, &|_, _| 0.0);
    }
    let saved = mgr.to_save_state();
    let json = serde_json::to_string(&saved).expect("serialize");
    let decoded: MegaHerdSaveState = serde_json::from_str(&json).expect("deserialize");

    let mut restored = MegaHerdManager::new(c.clone(), graph.clone(), 42, Vec2::ZERO, Some(Vec2::ZERO), 25.0);
    restored.from_save_state(&decoded);
    assert_eq!(restored.herds().len(), mgr.herds().len());
    for (a, b) in mgr.herds().iter().zip(restored.herds()) {
        assert_eq!(a.id, b.id);
        assert!((a.position - b.position).length() < 1e-3);
        assert_eq!(a.total_size(), b.total_size());
        assert!((a.speed - b.speed).abs() < 1e-6);
    }

    // Old save with empty JSON `{}` or no key loads cleanly with defaults and keeps initial herds.
    let old_save: MegaHerdSaveState = serde_json::from_str("{}").expect("old empty save");
    assert!(old_save.herds.is_empty());
    let mut from_old = MegaHerdManager::new(c, graph, 42, Vec2::ZERO, Some(Vec2::ZERO), 25.0);
    let expected_count = from_old.herds().len();
    from_old.from_save_state(&old_save);
    assert_eq!(from_old.herds().len(), expected_count);
}

#[test]
fn deterministic_under_fixed_dt_and_godot_yaw_parity() {
    let c = cfg();
    let graph = square_town_graph(&c);
    let mut a = MegaHerdManager::new(c.clone(), graph.clone(), 1234, Vec2::ZERO, Some(Vec2::ZERO), 25.0);
    let mut b = MegaHerdManager::new(c, graph, 1234, Vec2::ZERO, Some(Vec2::ZERO), 25.0);
    let dt = 1.0 / 30.0;
    for _ in 0..180 {
        a.step(dt, Vec2::ZERO, &|_| 0, 60, 0, &|_, _| 0.0);
        b.step(dt, Vec2::ZERO, &|_| 0, 60, 0, &|_, _| 0.0);
    }
    for (ha, hb) in a.herds().iter().zip(b.herds()) {
        assert_eq!(ha.position, hb.position);
        assert_eq!(ha.heading, hb.heading);
        assert_eq!(ha.total_size(), hb.total_size());
    }

    // Facing east (+X) in Godot convention is yaw -PI/2.
    let east_yaw = yaw_from_dir(Vec2::X);
    assert!((east_yaw - (-std::f32::consts::FRAC_PI_2)).abs() < 1e-5);
    assert!((dir_from_yaw(east_yaw) - Vec2::X).length() < 1e-5);
}
