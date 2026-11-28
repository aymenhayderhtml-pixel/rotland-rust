//! R46a-06: headless walk from the street, down a kiosk shaft, through the ticket hall and the stair,
//! to the platform. Floors and walls are the station colliders from `world` (no models pack needed).

use glam::{IVec2, Vec2, Vec3};
use physics::{CHUNK_SAMPLES, CHUNK_SIZE, CharacterMover, PhysicsWorld};
use world::metro::config::MetroConfig;
use world::metro::layout::MetroLayout;
use world::metro::place::MetroSite;
use world::metro::subway::{SubwayStation, subway_stations};
use world::metro::subway_cut::cut_cells;
use world::metro::subway_walk::station_colliders;

/// Walk speed on the street, the ramps and the floors (m/s). // new: DECISIONS 2026-11-28 (walk test speed)
const WALK_SPEED: f32 = 2.5;
/// Simulated time limit for one walk (s). // new: DECISIONS 2026-11-28 (walk test limit)
const TIME_LIMIT_S: f32 = 60.0;
/// Fixed simulation step (s). // new: DECISIONS 2026-11-28 (60 Hz walk step)
const DT: f32 = 1.0 / 60.0;
/// Gravity (m/s^2), Earth value. // new: DECISIONS 2026-11-28 (walk test gravity)
const GRAVITY: f32 = 9.81;
/// A waypoint counts as reached inside this horizontal distance (m). // new: DECISIONS 2026-11-28
const WAYPOINT_M: f32 = 0.4;
/// Time the walker stands still on the platform before the end check (s). // new: DECISIONS 2026-11-28
const SETTLE_S: f32 = 1.0;
/// Height tolerance for "on the floor" (m), from the R46a-06 task. // new: DECISIONS 2026-11-28
const FLOOR_TOL_M: f32 = 0.3;
/// Allowed dip below the platform floor before a fall counts (m). // new: DECISIONS 2026-11-28
const FALL_TOL_M: f32 = 0.5;
/// Allowed rise above the street or the hall floor (m). // new: DECISIONS 2026-11-28
const RISE_TOL_M: f32 = 0.2;
/// Street step taken past the kiosk front before going down (m). // new: DECISIONS 2026-11-28
const STREET_STEP_M: f32 = 2.0;
/// Tag for walk colliders (any non-zero value). // new: DECISIONS 2026-11-28
const WALK_TAG: u128 = 0x5A6B_0046;

/// One walk: every simulated step as (waypoint index, position), plus what was reached.
#[derive(Debug)]
pub struct WalkLog {
    pub samples: Vec<(usize, Vec3)>,
    pub hall_reached: bool,
    pub platform_reached: bool,
    pub seconds: f32,
}

fn stations() -> Vec<SubwayStation> {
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

fn station(id: &str) -> SubwayStation {
    stations().into_iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no station {id}"))
}

/// Waypoints (world XYZ) for one kiosk: street step, kiosk edge, shaft bottom (hall floor),
/// ramp top (hall floor), platform edge and platform centre (platform floor).
fn kiosk_route(st: &SubwayStation, kiosk: usize) -> Vec<Vec3> {
    let d = &st.layout;
    let (g, h, p) = (st.ground_y, st.hall_floor_y, st.platform_floor_y);
    let k = d.plan.kiosk_centres_m[kiosk];
    let kz1 = k[1] + d.sizes.kiosk_m[1] * 0.5;
    let kz0 = k[1] - d.sizes.kiosk_m[1] * 0.5;
    let hall_z0 = d.plan.hall_centre_m[1] - d.sizes.hall_m[1] * 0.5;
    let plat_z1 = d.plan.platform_centre_m[1] + d.sizes.platform_m[1] * 0.5;
    let hx = d.plan.hall_centre_m[0];
    let local = [
        (Vec2::new(k[0], kz1 + STREET_STEP_M), g),
        (Vec2::new(k[0], kz1), g),
        (Vec2::new(k[0], kz0), h),
        (Vec2::new(hx, hall_z0), h),
        (Vec2::new(hx, plat_z1), p),
        (Vec2::from(d.plan.platform_centre_m), p),
    ];
    local
        .into_iter()
        .map(|(l, y)| {
            let w = st.to_world(l);
            Vec3::new(w.x, y, w.y)
        })
        .collect()
}

/// Physics world with the flat street ground (cut by the shafts) and the station colliders.
fn ground_world(st: &SubwayStation) -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    let heights = vec![st.ground_y; CHUNK_SAMPLES * CHUNK_SAMPLES];
    let lo = ((st.footprint_min - Vec2::splat(CHUNK_SIZE)) / CHUNK_SIZE).floor();
    let hi = ((st.footprint_max + Vec2::splat(CHUNK_SIZE)) / CHUNK_SIZE).floor();
    for cz in lo.y as i32..=hi.y as i32 {
        for cx in lo.x as i32..=hi.x as i32 {
            let coord = IVec2::new(cx, cz);
            match cut_cells(std::slice::from_ref(st), coord) {
                Some(holes) => world.add_ground_chunk_with_holes_deferred(coord, &heights, &holes),
                None => world.add_ground_chunk_deferred(coord, &heights),
            };
        }
    }
    for set in station_colliders(st) {
        world.add_static_tagged_deferred(&[set], Vec3::ZERO, 0.0, 1.0, WALK_TAG);
    }
    world.update_broad_phase();
    world
}

/// Walks from the kiosk's street step down to the platform centre. `Err` names the step where it stopped.
pub fn walk_to_platform(st: &SubwayStation, kiosk: usize) -> Result<WalkLog, String> {
    let world = ground_world(st);
    let route = kiosk_route(st, kiosk);
    let mover = CharacterMover::default();
    let (h, p) = (st.hall_floor_y, st.platform_floor_y);
    let last = route.len() - 1;
    let mut pos = route[0];
    let mut vy = 0.0_f32;
    let mut grounded = false;
    let mut idx = 1;
    let mut settle = 0.0_f32;
    let mut t = 0.0_f32;
    let mut log = WalkLog { samples: Vec::new(), hall_reached: false, platform_reached: false, seconds: 0.0 };
    while t < TIME_LIMIT_S {
        if idx <= last && Vec2::new(route[idx].x - pos.x, route[idx].z - pos.z).length() < WAYPOINT_M {
            idx += 1;
        }
        let dir = if idx <= last {
            let d = Vec2::new(route[idx].x - pos.x, route[idx].z - pos.z);
            d.normalize_or_zero()
        } else {
            Vec2::ZERO
        };
        let v = Vec3::new(dir.x * WALK_SPEED, vy, dir.y * WALK_SPEED);
        let res = mover.move_and_slide(&world, pos, v, DT);
        pos = res.position;
        grounded = res.on_floor;
        vy = if grounded { 0.0 } else { vy - GRAVITY * DT };
        t += DT;
        log.samples.push((idx, pos));
        if idx >= 3 && (pos.y - h).abs() <= FLOOR_TOL_M {
            log.hall_reached = true;
        }
        if pos.y < p - FALL_TOL_M {
            return Err(format!("fell through at step {} (waypoint {idx}) at {}", log.samples.len(), fmt(pos)));
        }
        if idx > last {
            settle += DT;
            if settle >= SETTLE_S {
                break;
            }
        }
    }
    log.seconds = t;
    let on_platform = idx > last && grounded && (pos.y - p).abs() <= FLOOR_TOL_M;
    if on_platform && log.hall_reached {
        log.platform_reached = true;
        Ok(log)
    } else {
        Err(format!(
            "stuck at step {} (waypoint {idx} of {last}) at {}, after {:.1} s",
            log.samples.len(),
            fmt(pos),
            t
        ))
    }
}

fn fmt(p: Vec3) -> String {
    format!("x {:.2} y {:.2} z {:.2}", p.x, p.y, p.z)
}

#[test]
fn walk_from_street_reaches_the_platform_on_the_floor() {
    let st = station("centre");
    let log = walk_to_platform(&st, 0).unwrap_or_else(|e| panic!("centre walk failed: {e}"));
    assert!(log.hall_reached, "never stood on the ticket hall floor");
    assert!(log.platform_reached, "did not reach the platform floor");
    assert!(log.seconds <= TIME_LIMIT_S);
}

#[test]
fn walk_never_climbs_to_the_street_or_the_roof_and_never_falls_through() {
    let st = station("centre");
    let log = walk_to_platform(&st, 0).unwrap_or_else(|e| panic!("centre walk failed: {e}"));
    let (g, h, p) = (st.ground_y, st.hall_floor_y, st.platform_floor_y);
    for (idx, pos) in &log.samples {
        assert!(pos.y <= g + RISE_TOL_M, "walker above the street at {}", fmt(*pos));
        assert!(pos.y >= p - FALL_TOL_M, "walker fell below the platform at {}", fmt(*pos));
        if *idx >= 3 {
            // Past the shaft bottom: only the hall floor, the stair and the platform are below.
            // Standing on the hall ceiling (above the floor) or snapped back to the street is a bug.
            assert!(pos.y <= h + FLOOR_TOL_M, "walker above the hall floor at {}", fmt(*pos));
        }
    }
}

#[test]
fn walk_from_both_kiosks_of_every_station_reaches_the_platform() {
    let mut failures = Vec::new();
    for st in stations() {
        for kiosk in 0..st.layout.plan.kiosk_centres_m.len() {
            if let Err(e) = walk_to_platform(&st, kiosk) {
                failures.push(format!("{} kiosk {kiosk}: {e}", st.id));
            }
        }
    }
    assert!(failures.is_empty(), "walk failures:\n{}", failures.join("\n"));
}
