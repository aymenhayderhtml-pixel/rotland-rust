//! Wading and route tests (R52-11). Names contain `ride_play`, so `tools/gate.sh --test ride_play`
//! runs them. The planner tests use made-up terrain; the crossing, lake, rider and landing tests use
//! the real world (seed 42, the same as the other ride tests).

use game::horses::ride::{RideConfig, water_factor};
use game::swimming::{SwimmingConfig, river_zone_at};
use glam::{Vec2, Vec3};
use physics::PhysicsWorld;
use world::{LakeZone, WorldGenerator};

use super::motion::{flat_right, terrain_blocked, walk, water_depth};
use super::route_plan::{Terrain, edge_ok, plan_route};
use super::run_route::plan_for;
use crate::boat_world::seated_water::water_for_player;

/// The camp sits at the origin (`data/build_parts.json` campPos).
const CAMP: Vec2 = Vec2::new(0.0, 0.0);
const FRAME: f32 = 1.0 / 60.0;

fn world() -> WorldGenerator {
    WorldGenerator::from_data_dir(42, paths::repo_path("data")).expect("world generator loads")
}

fn blackwater(wgen: &WorldGenerator) -> Vec2 {
    wgen.towns().iter().find(|t| t.name == "Blackwater").expect("Blackwater exists").center
}

/// Metres of water over the ground at `p`.
fn depth(wgen: &WorldGenerator, p: Vec2) -> f32 {
    water_depth(wgen, p.x, p.y, wgen.height(p.x, p.y))
}

/// Walks the ridden horse in the real world with no props: trot or gallop speed, slowed in water as
/// the ride does (`water_factor`). Returns every position, one per frame.
fn drive(wgen: &WorldGenerator, start: Vec2, dir: Vec2, speed: f32, frames: usize, wade: f32) -> Vec<Vec3> {
    let physics = PhysicsWorld::new();
    let ground = |x: f32, z: f32| wgen.height(x, z);
    let blocked = |p: Vec2| terrain_blocked(wgen, p, wgen.height(p.x, p.y), wade);
    let cfg = RideConfig { shallow_max_depth_m: wade, ..RideConfig::default() };
    let mut pos = Vec3::new(start.x, ground(start.x, start.y), start.y);
    let mut out = vec![pos];
    let d = dir.normalize();
    for _ in 0..frames {
        let k = water_factor(depth(wgen, Vec2::new(pos.x, pos.z)), &cfg).unwrap_or(0.0);
        let vel = Vec3::new(d.x, 0.0, d.y) * speed * k;
        pos = walk(&physics, pos, vel, FRAME, &blocked, &ground);
        out.push(pos);
    }
    out
}

/// Metres along the camp -> Blackwater line where the search for the river starts (the river is near
/// (2854, 694), about 2940 m out; the search covers 2800-3100 m).
const RIVER_FROM_M: f32 = 2800.0;

/// The point `m` metres out from the camp along `dir`.
fn on_line(dir: &Vec2, m: f32) -> Vec2 {
    CAMP + *dir * m
}

/// The first point on the line from `from` along `dir` (1 m steps, `max_m` at most) that is wet.
fn first_wet(wgen: &WorldGenerator, from: Vec2, dir: Vec2, max_m: usize) -> Option<Vec2> {
    (0..max_m).map(|i| from + dir * i as f32).find(|p| depth(wgen, *p) > 0.0)
}

#[test]
fn ride_play_planner_goes_through_the_gap_in_a_wall() {
    // A wall of blocked ground at x 40..50 with a gap for |z| <= 20
    let blocked = |p: Vec2| (40.0..50.0).contains(&p.x) && p.y.abs() > 20.0;
    let ground = |_: Vec2| 0.0;
    let t = Terrain { blocked: &blocked, ground: &ground };
    let route = plan_route(Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0), 35.0, &t).expect("a route through the gap");
    let limit = 35f32.to_radians().tan();
    for w in route.windows(2) {
        assert!(edge_ok(w[0], w[1], limit, &t), "every leg is legal: {:?} -> {:?}", w[0], w[1]);
    }
    let crossing = route.windows(2).find(|w| w[0].x <= 45.0 && w[1].x >= 45.0).expect("the route crosses the wall");
    assert!(crossing[0].y.abs() <= 20.0 + 1e-3, "the crossing is inside the gap (z {:.1})", crossing[0].y);
    assert!(route.last().unwrap().distance(Vec2::new(100.0, 0.0)) <= 10.0 + 1e-3, "it ends at the goal");
}

#[test]
fn ride_play_planner_refuses_a_58_deg_ridge_and_uses_the_gentle_gap() {
    // Grade 1.6 (58 deg) across x 40..42, except a gentle ramp (grade 0.2) for |z| <= 10
    let blocked = |_: Vec2| false;
    let ground = |p: Vec2| {
        if (40.0..42.0).contains(&p.x) {
            if p.y.abs() <= 10.0 { 0.2 * (p.x - 40.0) } else { 1.6 * (p.x - 40.0) }
        } else {
            0.0
        }
    };
    let t = Terrain { blocked: &blocked, ground: &ground };
    let route = plan_route(Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0), 35.0, &t).expect("a route round the ridge");
    let crossing = route.windows(2).find(|w| w[0].x <= 41.0 && w[1].x >= 41.0).expect("the route crosses the ridge line");
    assert!(crossing[0].y.abs() <= 10.0 + 1e-3, "the route uses the gentle gap (z {:.1})", crossing[0].y);
    assert!(edge_ok(crossing[0], crossing[1], 35f32.to_radians().tan(), &t), "the crossing is under 35 deg");
}

#[test]
fn ride_play_planner_finds_no_route_through_a_full_wall() {
    let blocked = |p: Vec2| (40.0..50.0).contains(&p.x);
    let ground = |_: Vec2| 0.0;
    let t = Terrain { blocked: &blocked, ground: &ground };
    assert!(plan_route(Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0), 35.0, &t).is_none(), "a wall with no gap stops the plan");
}

#[test]
fn ride_play_planner_open_ground_is_one_straight_leg() {
    let blocked = |_: Vec2| false;
    let ground = |_: Vec2| 0.0;
    let t = Terrain { blocked: &blocked, ground: &ground };
    let route = plan_route(Vec2::new(0.0, 0.0), Vec2::new(500.0, 0.0), 35.0, &t).expect("open ground has a route");
    assert!(route.len() <= 3, "string pull leaves a straight line, got {} points", route.len());
}

#[test]
fn ride_play_wade_crossing_on_the_camp_blackwater_line() {
    // The horse wades the 0.80 m river on the camp -> Blackwater line: it reaches the far bank,
    // never goes deeper than 0.9 m, and trots at 0.6x in the water.
    let wgen = world();
    let dir = (blackwater(&wgen) - CAMP).normalize();
    let wet = first_wet(&wgen, on_line(&dir, RIVER_FROM_M), dir, 600).expect("the river is on the line from 2800 m out");
    let bank = wet - dir * 60.0;
    let track = drive(&wgen, bank, dir, 4.0, 60 * 120, 0.9);
    let mut max_depth = 0.0f32;
    let mut wet_speed = Vec::new();
    let mut far_bank = false;
    for w in track.windows(2) {
        let p = Vec2::new(w[1].x, w[1].z);
        let d = depth(&wgen, p);
        max_depth = max_depth.max(d);
        if d > 0.0 {
            wet_speed.push(Vec2::new(w[1].x - w[0].x, w[1].z - w[0].z).length() / FRAME);
        } else if (p - wet).dot(dir) > 4.0 {
            far_bank = true;
        }
    }
    assert!(far_bank, "the horse reached the far bank");
    assert!(max_depth <= 0.9 + 1e-3, "never deeper than 0.9 m (deepest {max_depth:.3} m)");
    assert!(max_depth >= 0.7, "the crossing is the 0.80 m river (deepest {max_depth:.3} m)");
    let mean = wet_speed.iter().sum::<f32>() / wet_speed.len().max(1) as f32;
    assert!((mean - 2.4).abs() < 0.3, "in the river the horse trots at 0.6x (mean {mean:.2} m/s)");
}

#[test]
fn ride_play_lake_still_blocks_the_horse_before_0_9_m() {
    // From dry land, a gallop towards the lake centre stops the horse at 0.9 m of water.
    let wgen = world();
    let lake = wgen.lake().expect("the world has the lake");
    let centre = lake.center;
    let mut hit = None;
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::TAU / 8.0;
        let dir = Vec2::new(a.cos(), a.sin());
        let track = drive(&wgen, centre + dir * (lake.radius.x + 60.0), -dir, 9.0, 60 * 40, 0.9);
        let deepest = track.iter().map(|p| depth(&wgen, Vec2::new(p.x, p.z))).fold(0.0f32, f32::max);
        if deepest > 0.5 {
            hit = Some((track, deepest));
            break;
        }
    }
    let (track, deepest) = hit.expect("some approach to the lake reaches the water");
    assert!(deepest <= 0.95, "the lake stops the horse at 0.9 m (deepest {deepest:.3} m)");
    let last = track.last().unwrap();
    assert!(depth(&wgen, Vec2::new(last.x, last.z)) <= 0.9 + 1e-3, "the horse ends on the wading side");
}

#[test]
fn ride_play_rider_is_dry_seated_in_0_8_m_water() {
    let wgen = world();
    let swim = SwimmingConfig::default();
    let dir = (blackwater(&wgen) - CAMP).normalize();
    let p = (0..300)
        .map(|i| on_line(&dir, RIVER_FROM_M + i as f32))
        .find(|p| (0.75..=0.85).contains(&depth(&wgen, *p)))
        .expect("a 0.8 m river spot on the camp -> Blackwater line");
    let ground = wgen.height(p.x, p.y);
    let surface = wgen.rivers().water_at(p.x, p.y).expect("river surface");
    let feet = Vec3::new(p.x, ground + 0.1, p.y);
    let seated = water_for_player(LakeZone::Shallow, true, feet, surface, 100.0, false, &swim, FRAME);
    assert_eq!(seated.zone, LakeZone::Land, "seated: dry in 0.8 m of water");
    assert_eq!(seated.drowning_damage, 0.0, "seated: no drowning");
    assert_eq!(seated.stamina_drain, 0.0, "seated: no swim stamina loss");
    let on_foot = river_zone_at(feet.y, ground, Some(surface), &swim);
    assert_eq!(on_foot, LakeZone::Shallow, "on foot the same spot is shallow water, not deep");
}

#[test]
fn ride_play_getting_off_in_the_river_lands_shallow_not_deep() {
    let wgen = world();
    let swim = SwimmingConfig::default();
    let cfg = RideConfig::default();
    let dir = (blackwater(&wgen) - CAMP).normalize();
    let horse = (0..300)
        .map(|i| on_line(&dir, RIVER_FROM_M + i as f32))
        .find(|p| (0.75..=0.85).contains(&depth(&wgen, *p)))
        .expect("a 0.8 m river spot on the camp -> Blackwater line");
    // The horse faces the town; the rider lands 1 m to its left, the dismount lift above the ground
    let yaw = (-dir.x).atan2(-dir.y);
    let left = -flat_right(yaw);
    let land = horse + Vec2::new(left.x, left.z) * cfg.rider_side_offset_m;
    let ground = wgen.height(land.x, land.y);
    let surface = wgen.rivers().water_at(horse.x, horse.y).expect("river surface");
    let feet_y = ground + cfg.dismount_lift_m;
    let zone = river_zone_at(feet_y, ground, Some(surface), &swim);
    assert_ne!(zone, LakeZone::Deep, "the landing is not deep enough to swim");
    let res = water_for_player(zone, false, Vec3::new(land.x, feet_y, land.y), surface, 100.0, false, &swim, FRAME);
    assert_eq!(res.drowning_damage, 0.0, "the rider does not drown on landing");
}

#[test]
fn ride_play_route_camp_to_blackwater_is_legal_and_climbs_out() {
    // The planned route uses the real rules: every leg legal, and no uphill grade over 35 deg
    let wgen = world();
    let cfg = RideConfig::default();
    let route = plan_for(&wgen, CAMP, blackwater(&wgen), &cfg).expect("a route from the camp to Blackwater");
    let limit = cfg.max_slope_deg.to_radians().tan();
    let ground = |p: Vec2| wgen.height(p.x, p.y);
    let blocked = |p: Vec2| terrain_blocked(&wgen, p, ground(p), cfg.shallow_max_depth_m);
    let t = Terrain { blocked: &blocked, ground: &ground };
    let mut worst = 0.0f32;
    for w in route.windows(2) {
        assert!(edge_ok(w[0], w[1], limit, &t), "every leg is legal");
        let steps = w[0].distance(w[1]).ceil().max(1.0) as usize;
        for k in 0..steps {
            let a = w[0].lerp(w[1], k as f32 / steps as f32);
            let b = w[0].lerp(w[1], (k + 1) as f32 / steps as f32);
            worst = worst.max((ground(b) - ground(a)) / a.distance(b).max(1e-3));
        }
    }
    eprintln!("ride_play route: {} waypoints, worst uphill grade {:.1} deg", route.len(), worst.atan().to_degrees());
    assert!(worst.atan().to_degrees() <= cfg.max_slope_deg + 0.5, "the route never climbs over 35 deg");
}
