//! Headless route test for `--boat=motortrip` (R50-06b2): the motor boat, driven by the trip keys
//! through the real motor frame, goes from the island float spot to dock 0, stops and can get out,
//! in several lake layouts. It never bumps, never touches a dock or the land, and keeps clear of
//! the other moored boats.

use game::boats::{Boat, BoatConfig, MOTOR_BOAT_ID, MotorConfig, MotorState, dock_spots};
use game::swimming::is_on_dock;
use glam::Vec2;
use world::{LakeConfig, LakeLayout};

use crate::boat_ride::RiderInput;
use crate::boat_trip::motor_trip::{motor_trip_input, motor_trip_target};
use crate::boat_world::motor_ride::{MotorInput, NoiseTimer, motor_frame};
use crate::boat_world::motor_rider::motor_controls;
use crate::boat_world::motor_spots::island_float_spot;

/// Seconds the trip may take: well over the real time, so a stall shows as a failure.
const MAX_TRIP_SECONDS: f32 = 300.0;
/// Closest the hull centre may come to another moored boat (m).
// new: DECISIONS 2026-11-30 (R50-06b2: the route keeps 4 m between the hull and the other moored boats)
const OTHER_BOAT_CLEARANCE_M: f32 = 4.0;

/// The layouts the route must work in: the real seed-42 lake, eight camp and city layouts and four
/// lakes with no city (the same spread as the island tests in `world/tests/lake_island_tests.rs`).
fn layouts() -> Vec<LakeLayout> {
    let mut out = Vec::new();
    let wgen = world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("data");
    out.push(wgen.lake().expect("seed 42 lake").clone());
    let cfg = LakeConfig::load_from_file(paths::repo_path("data/lake.json")).expect("lake.json");
    let camp = Vec2::new(50.0, 100.0);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        let city = camp + Vec2::new(a.cos(), a.sin()) * 1500.0;
        out.push(LakeLayout::generate(42 + k, camp, Some(city), &cfg, |_| 10.0));
    }
    for seed in [1, 7, 1234, 9999] {
        out.push(LakeLayout::generate(seed, Vec2::ZERO, None, &cfg, |_| 10.0));
    }
    out
}

/// The four corners of the motor hull at `pos` facing `yaw`.
fn hull_corners(pos: Vec2, yaw: f32, cfg: &BoatConfig) -> [Vec2; 4] {
    let fwd = Vec2::new(-yaw.sin(), -yaw.cos());
    let right = Vec2::new(-fwd.y, fwd.x);
    let mut out = [Vec2::ZERO; 4];
    let mut i = 0;
    for f in [1.0f32, -1.0] {
        for r in [1.0f32, -1.0] {
            out[i] = pos + fwd * (f * cfg.hull_half_length_m) + right * (r * cfg.hull_half_width_m);
            i += 1;
        }
    }
    out
}

/// What one driven route found.
#[derive(Debug, Default)]
struct RouteReport {
    arrived: bool,
    seconds: f32,
    fuel_used: f32,
    /// Blocked steps (the hull hit a dock or the shore).
    blocks: usize,
    /// Hull corners on a dock or in too shallow water, at any step.
    bad_corner: bool,
    /// Closest approach to another moored boat (m).
    min_other: f32,
    final_speed: f32,
    final_pos: Vec2,
}

/// Drives the motor boat from the float spot to dock 0 with the trip keys, through `motor_frame`.
fn drive_route(lake: &LakeLayout) -> RouteReport {
    let mcfg = MotorConfig::default();
    let hull = mcfg.hull;
    let (start, yaw) = island_float_spot(lake, &hull).expect("island float spot");
    let target = motor_trip_target(lake).expect("dock 0 target");
    let others: Vec<Vec2> = dock_spots(lake, &hull)
        .iter()

        .map(|b| b.pos)
        .collect();
    let mut boat = Boat { id: MOTOR_BOAT_ID.into(), pos: start, yaw, speed: 0.0 };
    let mut state = MotorState { repaired: true, health: mcfg.max_health, fuel: mcfg.tank_litres, found: true };
    let mut timer = NoiseTimer::default();
    let mut rep = RouteReport { min_other: f32::MAX, ..RouteReport::default() };
    let dt = 1.0 / 30.0;
    let steps = (MAX_TRIP_SECONDS / dt) as usize;
    let fuel_start = state.fuel;
    for _ in 0..steps {
        let keys = RiderInput { dt, move_x: 0.0, move_y: 0.0, busy: false, two_handed: false, interact: false };
        let keys = motor_trip_input(&keys, &boat, target, &mcfg);
        let frame = motor_frame(
            &mut boat,
            &mut state,
            &mut timer,
            MotorInput { controls: motor_controls(keys.move_x, keys.move_y, false), dt, zombies: &[] },
            lake,
            &mcfg,
        );
        rep.seconds += dt;
        if frame.step.blocked.is_some() {
            rep.blocks += 1;
        }
        for c in hull_corners(boat.pos, boat.yaw, &hull) {
            if is_on_dock(lake, c) || lake.depth_at(c) < hull.min_water_depth_m {
                rep.bad_corner = true;
            }
        }
        for o in &others {
            rep.min_other = rep.min_other.min(boat.pos.distance(*o));
        }
        if keys.interact {
            rep.arrived = true;
            break;
        }
    }
    rep.fuel_used = fuel_start - state.fuel;
    rep.final_speed = boat.speed;
    rep.final_pos = boat.pos;
    rep
}

#[test]
fn motor_ride_trip_route_reaches_dock_zero_and_stops_in_every_layout() {
    let lakes = layouts();
    assert!(lakes.len() >= 13, "all the layouts are tested");
    for (i, lake) in lakes.iter().enumerate() {
        assert!(lake.island.is_some(), "layout {i} has the island");
        let rep = drive_route(lake);
        println!("layout {i}: {rep:?}");
        assert!(rep.arrived, "layout {i}: no arrival in {MAX_TRIP_SECONDS} s, at {:?}", rep.final_pos);
        assert_eq!(rep.blocks, 0, "layout {i}: the hull hit a dock or the shore");
        assert!(!rep.bad_corner, "layout {i}: a hull corner on a dock or in too shallow water");
        assert!(
            rep.min_other > OTHER_BOAT_CLEARANCE_M,
            "layout {i}: came within {:.2} m of another boat",
            rep.min_other
        );
        assert!(rep.final_speed.abs() <= 0.3, "layout {i}: not stopped ({} m/s)", rep.final_speed);
        assert!(rep.fuel_used > 0.0 && rep.fuel_used < MotorConfig::default().tank_litres, "layout {i}: fuel use {}", rep.fuel_used);
    }
}
