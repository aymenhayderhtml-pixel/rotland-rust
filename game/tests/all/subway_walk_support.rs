//! Shared helpers for the headless subway walk tests (R46a `subway_walk`, R46b `subway_tunnel_walk`):
//! the metro stations, the physics ground with the shaft holes, and the walk log.

use glam::{IVec2, Vec2, Vec3};
use physics::{CHUNK_SAMPLES, CHUNK_SIZE, PhysicsWorld};
use world::metro::config::MetroConfig;
use world::metro::layout::MetroLayout;
use world::metro::place::MetroSite;
use world::metro::subway::{SubwayStation, subway_stations};
use world::metro::subway_cut::cut_cells;

/// Tag for walk colliders (any non-zero value). // new: DECISIONS 2026-11-28 (walk test tag)
pub const WALK_TAG: u128 = 0x5A6B_0046;

/// One walk: every simulated step as (waypoint index, position), plus what was reached.
/// `hall_reached`: the walk got past the first step (R46a: the hall floor; R46b: the first mouth).
#[derive(Debug)]
pub struct WalkLog {
    pub samples: Vec<(usize, Vec3)>,
    pub hall_reached: bool,
    pub platform_reached: bool,
    pub seconds: f32,
}

impl WalkLog {
    pub fn new() -> Self {
        WalkLog { samples: Vec::new(), hall_reached: false, platform_reached: false, seconds: 0.0 }
    }
}

/// The R46a test city: the metro layout at a fixed site, and its stations.
pub fn stations() -> Vec<SubwayStation> {
    let cfg = MetroConfig::load_from_file(paths::repo_path("data/metro.json")).expect("data/metro.json");
    let site = MetroSite {
        key: cfg.key.clone(),
        name: cfg.name.clone(),
        center: Vec2::new(6000.0, 0.0),
        yaw: 0.3,
        half_size: cfg.size_blocks as f32 * cfg.block_size * 0.5,
        ground_y: 12.0,
    };
    subway_stations(&MetroLayout::generate(site, &cfg))
}

/// One station by id. Panics when it is missing.
pub fn station(id: &str) -> SubwayStation {
    stations().into_iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no station {id}"))
}

/// Physics world: the flat street ground (cut by the shafts of `stations`) and the given colliders.
/// Each collider set is added tagged with `WALK_TAG`; the broad phase is updated once at the end.
pub fn ground_world(stations: &[SubwayStation], sets: &[Vec<[f32; 3]>]) -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    let first = stations.first().expect("ground_world needs at least one station");
    let heights = vec![first.ground_y; CHUNK_SAMPLES * CHUNK_SAMPLES];
    let lo_w = stations.iter().fold(Vec2::splat(f32::MAX), |m, s| m.min(s.footprint_min));
    let hi_w = stations.iter().fold(Vec2::splat(f32::MIN), |m, s| m.max(s.footprint_max));
    let lo = ((lo_w - Vec2::splat(CHUNK_SIZE)) / CHUNK_SIZE).floor();
    let hi = ((hi_w + Vec2::splat(CHUNK_SIZE)) / CHUNK_SIZE).floor();
    for cz in lo.y as i32..=hi.y as i32 {
        for cx in lo.x as i32..=hi.x as i32 {
            let coord = IVec2::new(cx, cz);
            match cut_cells(stations, coord) {
                Some(holes) => world.add_ground_chunk_with_holes_deferred(coord, &heights, &holes),
                None => world.add_ground_chunk_deferred(coord, &heights),
            };
        }
    }
    for set in sets {
        world.add_static_tagged_deferred(std::slice::from_ref(set), Vec3::ZERO, 0.0, 1.0, WALK_TAG);
    }
    world.update_broad_phase();
    world
}

/// Formats a world point for a failure message.
pub fn fmt(p: Vec3) -> String {
    format!("x {:.2} y {:.2} z {:.2}", p.x, p.y, p.z)
}
