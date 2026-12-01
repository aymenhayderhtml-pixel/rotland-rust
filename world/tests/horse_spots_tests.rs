use glam::Vec2;
use paths::repo_path;
use world::{
    BiomeId, HerdPlaceConfig, ScatterPlacer, SettlementGround, WorldGenerator, herd_spots_near,
    plains_trip_sight_rate, plains_trip_stats,
};

const SEEDS: [i32; 5] = [42, 7, 13, 99, 2026];

fn gen_world(seed: i32) -> WorldGenerator {
    WorldGenerator::from_data_dir(seed, repo_path("data")).expect("world from data")
}

fn point_seg_dist(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_squared();
    if len_sq <= 1e-6 {
        return p.distance(a);
    }
    let t = ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0);
    p.distance(a + ab * t)
}

#[test]
fn horse_spots_config_loads_from_repo() {
    let cfg = HerdPlaceConfig::from_repo().expect("data/horse_herds.json must load");
    assert_eq!(cfg.cell_size_m, 260.0);
    assert_eq!(cfg.spawn_chance, 0.85);
    assert_eq!(cfg.herd_min, 3);
    assert_eq!(cfg.herd_max, 5);
    assert_eq!(cfg.core_margin_m, 2400.0);
    assert_eq!(cfg.sight_range_m, 110.0);
    assert_eq!(cfg.road_pad_m, 10.0);
    assert!(cfg.min_spacing_m > 0.0);
}

#[test]
fn horse_spots_multi_seed_valid_and_deterministic() {
    let cfg = HerdPlaceConfig::from_repo().expect("load horse_herds.json");
    for seed in SEEDS {
        let world = gen_world(seed);
        let spots_a = herd_spots_near(&world, Vec2::ZERO, cfg.core_margin_m, &cfg);
        let spots_b = herd_spots_near(&world, Vec2::ZERO, cfg.core_margin_m, &cfg);
        assert_eq!(spots_a, spots_b, "seed {seed} must be deterministic");
        assert!(!spots_a.is_empty(), "seed {seed} must have plains herds");

        for spot in &spots_a {
            let n = spot.member_offsets.len();
            assert!(
                (cfg.herd_min..=cfg.herd_max).contains(&n),
                "seed {seed} herd {} size {n} not in {}..={}",
                spot.herd_uid,
                cfg.herd_min,
                cfg.herd_max
            );
            for i in 0..n {
                for j in (i + 1)..n {
                    let a = spot.member_offsets[i].1;
                    let b = spot.member_offsets[j].1;
                    let d = Vec2::new(a.x - b.x, a.z - b.z).length();
                    assert!(
                        d >= cfg.min_spacing_m - 1e-4,
                        "seed {seed} herd {} members {i},{j} closer than {} m ({d:.3})",
                        spot.herd_uid,
                        cfg.min_spacing_m
                    );
                }
            }
            let mut pts = vec![spot.center];
            for &(_, off, coat) in &spot.member_offsets {
                assert!(coat < 4, "coat {coat} out of 0..4");
                pts.push(spot.center + off);
            }
            for p in pts {
                let xz = Vec2::new(p.x, p.z);
                assert_eq!(world.biome(p.x, p.z), BiomeId::Plains, "seed {seed} spot {p} not plains");
                assert!(world.rivers().water_at(p.x, p.z).is_none(), "seed {seed} spot {p} in river");
                if let Some(lake) = world.lake() {
                    assert!(lake.shore_distance(xz) > 0.0, "seed {seed} spot {p} in lake");
                }
                assert!(!world.indoors(p.x, p.z), "seed {seed} spot {p} indoors");
                assert!(world.town_at(p.x, p.z).is_none(), "seed {seed} spot {p} in town");
                assert!(
                    !SettlementGround::in_clear_zone(
                        world.settlements(),
                        p.x,
                        p.z,
                        cfg.settlement_clear_pad_m,
                        world.config().clear_radius
                    ),
                    "seed {seed} spot {p} in settlement clear zone"
                );
                if let Some(city) = world.city() {
                    assert!(!city.contains(xz), "seed {seed} spot {p} in city");
                    for w in city.road.windows(2) {
                        assert!(
                            point_seg_dist(xz, w[0], w[1]) > cfg.road_pad_m,
                            "seed {seed} spot {p} on city road"
                        );
                    }
                }
                if let Some(metro) = world.metro_world() {
                    assert!(!metro.layout.site.contains_square(xz), "seed {seed} spot {p} in metro");
                }
                if let Some((dist, _)) = world.roads().distance_to_road(xz) {
                    assert!(dist > cfg.road_pad_m, "seed {seed} spot {p} on road ({dist} m)");
                }
                let expected_y = world.height(p.x, p.z);
                assert!(
                    (p.y - expected_y).abs() < 1e-3,
                    "seed {seed} spot {p} not grounded (y={}, expected {expected_y})",
                    p.y
                );
                let slope = ScatterPlacer::ground_normal(&world, p.x, p.z)
                    .y
                    .clamp(-1.0, 1.0)
                    .acos()
                    .to_degrees();
                assert!(slope <= cfg.max_slope_deg + 0.1, "seed {seed} slope {slope} > {}", cfg.max_slope_deg);
            }
        }
    }
}

#[test]
fn horse_spots_plains_trips_see_herds_common_on_all_seeds() {
    let cfg = HerdPlaceConfig::from_repo().expect("load horse_herds.json");
    let trips = 100usize;
    let trip_len_m = 600.0f32;
    for seed in SEEDS {
        let world = gen_world(seed);
        let stats = plains_trip_stats(&world, trips, trip_len_m, &cfg);
        let rate = plains_trip_sight_rate(&world, trips, trip_len_m, &cfg);
        println!(
            "seed {seed}: herds={}, tested={}, hits={}, rate={rate:.3}",
            stats.herds, stats.tested, stats.hits
        );
        assert_eq!(
            stats.tested, trips,
            "seed {seed}: only tested {} of {trips} plains trips",
            stats.tested
        );
        assert!(
            (stats.hits as f32 / stats.tested as f32) >= 0.70,
            "seed {seed}: plains trip sight rate {:.3} ({}/{}) < 0.70 (herds={})",
            stats.hits as f32 / stats.tested as f32,
            stats.hits,
            stats.tested,
            stats.herds
        );
    }
}
