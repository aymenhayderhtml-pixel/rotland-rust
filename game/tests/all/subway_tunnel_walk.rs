//! R46b-06: headless walks through the two subway tunnels with the real character mover.
//! The walk is the proof that the tunnels are a real shortcut between the stations. No window,
//! no models pack: the colliders come from `world` (the same ones the game adds).

use glam::{Vec2, Vec3};
use physics::{CharacterMover, PhysicsWorld};
use world::metro::subway::SubwayStation;
use world::metro::subway_walk::{pillar_colliders, station_colliders_open};
use world::metro::subway_wall_solids::wall_colliders;
use world::metro::tunnel::{SubwayTunnel, default_tunnels, point_at_fraction, subway_tunnels};
use world::metro::tunnel_path::open_ends_for;
use world::metro::tunnel_walk::{tunnel_colliders, tunnel_walk_path};

use crate::subway_walk_support::{WalkLog, fmt, ground_world, stations};

/// Walk speed on the platform, in the tunnel and at the door (m/s). // new: DECISIONS 2026-11-28 (walk test speed)
const WALK_SPEED: f32 = 2.5;
/// Fixed simulation step (s). // new: DECISIONS 2026-11-28 (60 Hz walk step)
const DT: f32 = 1.0 / 60.0;
/// Gravity (m/s^2), Earth value. // new: DECISIONS 2026-11-28 (walk test gravity)
const GRAVITY: f32 = 9.81;
/// A waypoint counts as reached inside this horizontal distance (m). // new: DECISIONS 2026-11-28
const WAYPOINT_M: f32 = 0.4;
/// The walk ends inside this horizontal distance of the last point (m). // new: DECISIONS 2026-11-28
const END_M: f32 = 1.0;
/// Height tolerance for "on the floor" (m), from the R46a-06 task. // new: DECISIONS 2026-11-28
const FLOOR_TOL_M: f32 = 0.3;
/// Allowed dip below the tunnel floor before a fall counts (m). // new: DECISIONS 2026-11-28
const FALL_TOL_M: f32 = 0.5;
/// Allowed height below the street inside a tunnel (m): the walker never rises to the street. // new: DECISIONS 2026-11-28
const STREET_MARGIN_M: f32 = 1.5;
/// Platform point this far inside the open end, where the walk starts and ends (m). // new: DECISIONS 2026-11-28
const START_INSIDE_M: f32 = 4.0;
/// Time the straight walk gets to hit the wreck (s). // new: DECISIONS 2026-11-28 (walk test limit)
const STRAIGHT_LIMIT_S: f32 = 8.0;
/// Extra distance past the wreck ends the straight walk starts and aims beyond (m). // new: DECISIONS 2026-11-28
const STRAIGHT_PAD_M: f32 = 4.0;
/// Slack when a straight walk is said to stop at the wreck's near face (m). // new: DECISIONS 2026-11-28
const FACE_SLACK_M: f32 = 1.0;

/// Both stations, the tunnels between them, and the physics world with every collider.
fn setup() -> (Vec<SubwayStation>, Vec<SubwayTunnel>, PhysicsWorld) {
    let stations = stations();
    let tunnels = subway_tunnels(&stations);
    assert_eq!(tunnels.len(), 2, "the city has two tunnels");
    let mut sets = Vec::new();
    for st in &stations {
        sets.extend(station_colliders_open(st, open_ends_for(st, &stations)));
        sets.extend(wall_colliders(st, open_ends_for(st, &stations)));
        sets.extend(pillar_colliders(st));
    }
    for t in &tunnels {
        sets.extend(tunnel_colliders(t));
    }
    let world = ground_world(&stations, &sets);
    (stations, tunnels, world)
}

fn tunnel<'a>(tunnels: &'a [SubwayTunnel], id: &str) -> &'a SubwayTunnel {
    tunnels.iter().find(|t| t.id == id).unwrap_or_else(|| panic!("no tunnel {id}"))
}

fn by_id<'a>(stations: &'a [SubwayStation], id: &str) -> &'a SubwayStation {
    stations.iter().find(|s| s.id == id).unwrap_or_else(|| panic!("no station {id}"))
}

fn horiz(v: Vec3) -> f32 {
    Vec2::new(v.x, v.z).length()
}

/// Unit direction of the centreline at the wreck (horizontal).
fn wreck_dir(t: &SubwayTunnel) -> Vec2 {
    let f = default_tunnels().wreck_fraction;
    let a = point_at_fraction(t, f - 0.01);
    let b = point_at_fraction(t, f + 0.01);
    Vec2::new(b.x - a.x, b.z - a.z).normalize_or_zero()
}

/// Walk route for one tunnel: a platform point inside each open end, the walk path between them.
/// `t.centreline[0]` is the mouth at the `from` station and the last point the mouth at `to`.
fn route(t: &SubwayTunnel) -> Vec<Vec3> {
    let c = &t.centreline;
    let n = c.len();
    let out_a = (c[1] - c[0]).normalize_or_zero();
    let out_b = (c[n - 1] - c[n - 2]).normalize_or_zero();
    let mut points = vec![c[0] - out_a * START_INSIDE_M];
    points.extend(tunnel_walk_path(t));
    points.push(c[n - 1] + out_b * START_INSIDE_M);
    points
}

/// Result of one simulated walk.
struct Walk {
    log: WalkLog,
    reached: bool,
    last_idx: usize,
    end: Vec3,
}

/// Walks the route with the real mover. Stops at the last point (reached) or at the time limit.
/// `floor_y` is the floor height at the end (the end check).
fn walk(world: &PhysicsWorld, route: &[Vec3], floor_y: f32, limit_s: f32) -> Walk {
    let mover = CharacterMover::default();
    let last = route.len() - 1;
    let mut pos = route[0];
    let mut vy = 0.0_f32;
    let mut idx = 1;
    let mut t = 0.0_f32;
    let mut grounded = false;
    let mut log = WalkLog::new();
    let mut reached = false;
    while t < limit_s {
        if idx < last && horiz(route[idx] - pos) < WAYPOINT_M {
            idx += 1;
        }
        let target = route[idx];
        if idx == last && horiz(target - pos) < END_M && grounded && (pos.y - floor_y).abs() <= FLOOR_TOL_M {
            reached = true;
            break;
        }
        let dir = Vec2::new(target.x - pos.x, target.z - pos.z).normalize_or_zero();
        let v = Vec3::new(dir.x * WALK_SPEED, vy, dir.y * WALK_SPEED);
        let res = mover.move_and_slide(world, pos, v, DT);
        pos = res.position;
        grounded = res.on_floor;
        vy = if grounded { 0.0 } else { vy - GRAVITY * DT };
        t += DT;
        log.samples.push((idx, pos));
    }
    log.seconds = t;
    log.platform_reached = reached;
    // For tunnel walks `hall_reached` is the same as `platform_reached` (the walk got to the end).
    log.hall_reached = reached;
    Walk { log, reached, last_idx: idx, end: pos }
}

/// Walk that must reach the end. `Err` names the waypoint and the place where it got stuck.
fn walk_route(world: &PhysicsWorld, route: &[Vec3], floor_y: f32, limit_s: f32) -> Result<WalkLog, String> {
    let w = walk(world, route, floor_y, limit_s);
    if w.reached {
        Ok(w.log)
    } else {
        let last = route.len() - 1;
        Err(format!(
            "stuck at waypoint {} of {last} at {}, after {:.1} s",
            w.last_idx,
            fmt(w.end),
            w.log.seconds
        ))
    }
}

/// Walks from one station to the other through the tunnel between them (both directions use this).
fn walk_tunnel(t: &SubwayTunnel, world: &PhysicsWorld, to: &SubwayStation) -> Result<WalkLog, String> {
    let limit = default_tunnels().tunnel_walk_limit_s;
    walk_route(world, &route(t), to.platform_floor_y, limit)
}

#[test]
fn walk_centre_to_west_through_the_tunnel() {
    let (stations, tunnels, world) = setup();
    let t = tunnel(&tunnels, "centre_west");
    assert_eq!(t.from, "centre");
    assert_eq!(t.to, "west");
    let log = walk_tunnel(t, &world, by_id(&stations, "west"))
        .unwrap_or_else(|e| panic!("centre to west walk failed: {e}"));
    assert!(log.platform_reached, "did not reach the west platform");
    assert!(log.seconds <= default_tunnels().tunnel_walk_limit_s);
}

#[test]
fn walk_centre_to_east_through_the_tunnel() {
    let (stations, tunnels, world) = setup();
    let t = tunnel(&tunnels, "centre_east");
    assert_eq!(t.from, "centre");
    assert_eq!(t.to, "east");
    let log = walk_tunnel(t, &world, by_id(&stations, "east"))
        .unwrap_or_else(|e| panic!("centre to east walk failed: {e}"));
    assert!(log.platform_reached, "did not reach the east platform");
}

#[test]
fn walk_never_leaves_the_tunnel_floor_or_rises_to_the_street() {
    let (stations, tunnels, world) = setup();
    for (id, to) in [("centre_west", "west"), ("centre_east", "east")] {
        let t = tunnel(&tunnels, id);
        let log = walk_tunnel(t, &world, by_id(&stations, to)).unwrap_or_else(|e| panic!("{id} walk failed: {e}"));
        let floor = t.centreline[0].y;
        let ceiling_street = t.street_y - STREET_MARGIN_M;
        for (idx, pos) in &log.samples {
            assert!(pos.y <= ceiling_street, "{id}: walker rose to the street at waypoint {idx}, {}", fmt(*pos));
            assert!(pos.y >= floor - FALL_TOL_M, "{id}: walker fell below the tunnel floor, {}", fmt(*pos));
        }
    }
}

#[test]
fn straight_line_through_the_wreck_is_blocked() {
    let (_stations, tunnels, world) = setup();
    let t = tunnel(&tunnels, "centre_west");
    let dir = wreck_dir(t);
    let c = t.wreck.centre;
    let half = t.wreck.length_m * 0.5;
    let reach = half + STRAIGHT_PAD_M;
    let start = Vec3::new(c.x - dir.x * reach, c.y, c.z - dir.y * reach);
    let aim = Vec3::new(c.x + dir.x * reach, c.y, c.z + dir.y * reach);
    let w = walk(&world, &[start, aim], c.y, STRAIGHT_LIMIT_S);
    assert!(!w.reached, "a straight line through the wreck centre must not get past it");
    let progress = |p: &Vec3| (Vec2::new(p.x - c.x, p.z - c.z)).dot(dir);
    let furthest = w.log.samples.iter().map(|(_, p)| progress(p)).fold(f32::MIN, f32::max);
    assert!(furthest < -half + 0.1, "walker got past the wreck's near face: progress {furthest:.2} m");
    assert!(furthest > -half - FACE_SLACK_M, "walker never reached the wreck: progress {furthest:.2} m");
}

#[test]
fn walk_into_the_service_room_through_the_door() {
    let (_stations, tunnels, world) = setup();
    let t = tunnel(&tunnels, "centre_west");
    let door = t.doors.first().expect("the tunnel has one service door");
    // The walkway point before the wreck is the first walk-path point that is not a centreline point.
    let walkway = tunnel_walk_path(t)
        .into_iter()
        .find(|p| !t.centreline.contains(p))
        .expect("the walk path has a walkway point");
    let route = [walkway, door.at, t.room_centre];
    let floor = t.room_centre.y;
    let limit = default_tunnels().tunnel_walk_limit_s;
    let log = walk_route(&world, &route, floor, limit).unwrap_or_else(|e| panic!("room walk failed: {e}"));
    let last = log.samples.last().expect("the walk took steps").1;
    assert!(horiz(last - t.room_centre) <= END_M, "not in the room at {}", fmt(last));
    assert!((last.y - floor).abs() <= FLOOR_TOL_M, "not on the room floor at {}", fmt(last));
}
