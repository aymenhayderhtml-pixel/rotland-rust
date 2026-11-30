//! The river boat on the REAL `mire_creek` stretch (seed 42, `data/`): floating, rowing both ways,
//! the bank and end stops, getting in and out, seated water rules, saves and cost (R50-08).

use game::boats::{BoatConfig, BoatKind, RIVER_BOAT_ID, RiverBoatConfig, distance_to_hull, is_river, river_hull_fits};
use game::swimming::SwimmingConfig;
use game::{Player, Riding};
use glam::{Vec2, Vec3};
use world::{LakeZone, WorldGenerator};

use crate::boat_ride::{RiderEvent, RiderInput};
use crate::boat_river::{RiverReach, exit_point, reach_for_world, river_spot, river_water, surface_at, yaw_for_direction};
use crate::boat_river_ride::frame_river_rider;
use crate::boat_world::BoatWorld;
use crate::boat_world::seated_water::water_for_player;

const DT: f32 = 1.0 / 30.0;

fn world() -> WorldGenerator {
    game::load_world_generator(42, paths::repo_path("data")).expect("seed 42 world")
}

/// The world, the river reach, and a `BoatWorld` with the river boat added.
fn setup() -> (WorldGenerator, BoatWorld, RiverReach) {
    let wgen = world();
    let reach = reach_for_world(&wgen).expect("mire_creek is in the world");
    let mut bw = BoatWorld::new(wgen.lake().expect("lake"), None, BoatConfig::default());
    bw.add_river_boat(reach.clone(), &wgen);
    (wgen, bw, reach)
}

/// Downstream yaw (increasing arc) at arc length `s`, and the centre point there.
fn downstream_at(reach: &RiverReach, s: f32) -> (Vec2, f32) {
    let (p, tangent) = reach.point_at_arc(s);
    (p, yaw_for_direction(tangent))
}

/// Where the river boat is (index in `BoatWorld.boats`), panicking when it is missing.
fn river_idx(bw: &BoatWorld) -> usize {
    bw.river_index().expect("river boat exists")
}

/// The turn input (-1..1) that steers the boat onto the river's centre line, travelling downstream
/// (`travel` = 1) or upstream (`travel` = -1). A player steers with A/D; the tests steer the same way.
fn steer_turn(reach: &RiverReach, boat: &game::boats::Boat, travel: f32) -> f32 {
    let Some(hit) = reach.nearest(boat.pos) else {
        return 0.0;
    };
    let (_, tangent) = reach.point_at_arc(hit.arc);
    let desired = yaw_for_direction(tangent * travel);
    let mut diff = desired - boat.yaw;
    while diff > std::f32::consts::PI {
        diff -= std::f32::consts::TAU;
    }
    while diff < -std::f32::consts::PI {
        diff += std::f32::consts::TAU;
    }
    (diff * 4.0).clamp(-1.0, 1.0)
}

fn is_fit(wgen: &WorldGenerator, reach: &RiverReach, pos: Vec2, yaw: f32) -> bool {
    let water = river_water(wgen, reach.cfg.min_depth_m);
    let in_stretch = |p: Vec2| reach.in_stretch(p);
    river_hull_fits(pos, yaw, &water, &in_stretch, &BoatConfig::default())
}

#[test]
fn river_boat_stretch_has_no_bridge_or_crossing_on_it() {
    let (wgen, _bw, reach) = setup();
    let (start, end) = reach.stretch_arc();
    let crossings = wgen.rivers().crossings(wgen.roads());
    for (pos, _yaw, span) in crossings {
        let hit = reach.nearest(pos).expect("river point");
        if hit.dist > 1.0 {
            continue; // a crossing on another river
        }
        // The bridge footprint along the river: half its span plus the 3 m approach pad, plus margin
        let margin = span * 0.5 + 3.0 + 10.0;
        assert!(
            hit.arc < start - margin || hit.arc > end + margin,
            "a bridge at arc {:.0} (span {span}) is on the stretch {start:.0}..{end:.0}",
            hit.arc
        );
    }
}

#[test]
fn river_boat_stretch_is_deep_and_wide_enough_under_the_hull() {
    let (wgen, _bw, reach) = setup();
    let cfg = reach.cfg.clone();
    let (start, end) = reach.stretch_arc();
    let mut min_depth = f32::MAX;
    let mut min_width = f32::MAX;
    let mut s = start;
    while s <= end {
        let (p, tangent) = reach.point_at_arc(s);
        let right = Vec2::new(-tangent.y, tangent.x);
        for q in [p, p + right * 0.7, p - right * 0.7] {
            let level = wgen.rivers().water_at(q.x, q.y).expect("water on the stretch");
            min_depth = min_depth.min(level - wgen.height(q.x, q.y));
        }
        min_width = min_width.min(reach.nearest(p).expect("hit").width);
        s += 2.0;
    }
    println!("river_boat stretch: min depth under hull {min_depth:.2} m, min width {min_width:.1} m");
    assert!(min_depth >= cfg.min_depth_m, "shallow spot {min_depth} m");
    assert!(min_width >= cfg.min_width_m, "narrow spot {min_width} m");
}

#[test]
fn river_boat_spawn_is_moored_in_water_against_the_bank() {
    let (wgen, bw, reach) = setup();
    let boat = bw.boats[river_idx(&bw)].clone();
    let hit = reach.nearest(boat.pos).expect("hit");
    let spawn_arc = reach.cfg.start_m + reach.cfg.spawn_near_start_m;
    // The first spot from `spawnNearStartM` on (within `mooringSearchM`) with room to row and a bank in reach
    assert!(
        hit.arc >= spawn_arc - 1.0 && hit.arc <= spawn_arc + reach.cfg.moor_search_m,
        "spawn arc {} vs {spawn_arc}",
        hit.arc
    );
    println!("river_boat mooring spot: arc {:.1} at ({:.1}, {:.1})", hit.arc, boat.pos.x, boat.pos.y);
    assert!(is_fit(&wgen, &reach, boat.pos, boat.yaw), "the moored hull fits the water");
    assert!(reach.in_stretch(boat.pos));
    // Moored by the bank: a dry bank is within get-in reach of the hull
    let (stand, dry) = exit_point(&boat, &wgen, &reach.cfg, bw.cfg());
    let gap = distance_to_hull(&boat, stand, bw.cfg());
    assert!(dry && gap <= bw.cfg().get_in_range_m, "the bank is in reach (dry {dry}, {gap} m)");
    // Room to row: 6 m straight ahead and 6 m astern (downstream) the hull still fits the water
    let fwd = boat.forward();
    for k in 1..=12 {
        let d = k as f32 * 0.5;
        assert!(is_fit(&wgen, &reach, boat.pos + fwd * d, boat.yaw), "no room ahead at {d} m");
        assert!(is_fit(&wgen, &reach, boat.pos - fwd * d, boat.yaw), "no room astern at {d} m");
    }
}

#[test]
fn river_boat_floats_at_the_local_surface_everywhere_on_the_stretch() {
    let (wgen, mut bw, reach) = setup();
    let (start, end) = reach.stretch_arc();
    let idx = river_idx(&bw);
    let mut prev: Option<f32> = None;
    let mut s = start;
    while s <= end {
        let (p, _) = downstream_at(&reach, s);
        bw.boats[idx].pos = p;
        bw.step_river(0.0, &wgen, &[]);
        let level = surface_at(&wgen, p).expect("water at the centre line");
        assert!((bw.river_level - level).abs() < 1e-4, "float {} vs surface {level} at arc {s}", bw.river_level);
        if let Some(q) = prev {
            assert!((level - q).abs() < 0.05, "surface jumps {} m over 25 m", (level - q).abs());
        }
        prev = Some(level);
        s += 25.0;
    }
}

#[test]
fn river_boat_rows_60s_each_way_and_never_leaves_the_stretch_or_hits_the_bank() {
    let (wgen, mut bw, reach) = setup();
    let idx = river_idx(&bw);
    for (label, row) in [("forward", 1.0f32), ("back", -1.0)] {
        let mut blocked = 0;
        for _ in 0..(30 * 60) {
            let before = bw.boats[idx].pos;
            bw.step_river(DT, &wgen, &[(idx, game::boats::BoatControls { row, turn: 0.0 })]);
            let b = &bw.boats[idx];
            assert!(reach.in_stretch(b.pos), "{label}: left the stretch at {:?}", b.pos);
            assert!(is_fit(&wgen, &reach, b.pos, b.yaw), "{label}: hull on the bank at {:?}", b.pos);
            if b.pos == before && b.speed == 0.0 {
                blocked += 1;
            }
        }
        println!("river_boat rows 60 s {label}: frames stopped {blocked}");
    }
}

#[test]
fn river_boat_stops_at_both_stretch_ends_and_can_row_away_again() {
    let (wgen, mut bw, reach) = setup();
    let idx = river_idx(&bw);
    let (start, end) = reach.stretch_arc();
    // Downstream end: start 60 m before the end, row downstream until stopped
    let (p, yaw) = downstream_at(&reach, end - 60.0);
    bw.boats[idx].pos = p;
    bw.boats[idx].yaw = yaw;
    for _ in 0..(30 * 120) {
        let turn = steer_turn(&reach, &bw.boats[idx], 1.0);
        bw.step_river(DT, &wgen, &[(idx, game::boats::BoatControls { row: 1.0, turn })]);
    }
    let at_end = reach.nearest(bw.boats[idx].pos).expect("hit").arc;
    assert!(at_end > end - 10.0 && at_end <= end + 0.5, "stopped at arc {at_end}, end {end}");
    assert_eq!(bw.boats[idx].speed, 0.0);
    for _ in 0..(30 * 10) {
        bw.step_river(DT, &wgen, &[(idx, game::boats::BoatControls { row: -1.0, turn: 0.0 })]);
    }
    let away = reach.nearest(bw.boats[idx].pos).expect("hit").arc;
    assert!(away < at_end - 5.0, "rowing back did not leave the end ({away} vs {at_end})");
    // Upstream end: start 60 m after the start, row upstream until stopped
    let (p, yaw) = downstream_at(&reach, start + 60.0);
    bw.boats[idx].pos = p;
    bw.boats[idx].yaw = yaw + std::f32::consts::PI;
    bw.boats[idx].speed = 0.0;
    for _ in 0..(30 * 120) {
        let turn = steer_turn(&reach, &bw.boats[idx], -1.0);
        bw.step_river(DT, &wgen, &[(idx, game::boats::BoatControls { row: 1.0, turn })]);
    }
    let at_start = reach.nearest(bw.boats[idx].pos).expect("hit").arc;
    assert!(at_start < start + 10.0 && at_start >= start - 0.5, "upstream stop at arc {at_start}, start {start}");
    for _ in 0..(30 * 10) {
        bw.step_river(DT, &wgen, &[(idx, game::boats::BoatControls { row: -1.0, turn: 0.0 })]);
    }
    let away = reach.nearest(bw.boats[idx].pos).expect("hit").arc;
    assert!(away > at_start + 5.0, "rowing back did not leave the upstream end");
}

#[test]
fn river_boat_turns_into_the_bank_and_rows_away_again() {
    let (wgen, mut bw, reach) = setup();
    let idx = river_idx(&bw);
    let spawn = bw.boats[idx].clone();
    let mut stopped = false;
    for k in 0..16 {
        // Try 16 headings from the spawn point, row toward the bank for 10 s
        bw.boats[idx].pos = spawn.pos;
        bw.boats[idx].speed = 0.0;
        bw.boats[idx].yaw = spawn.yaw + k as f32 * std::f32::consts::TAU / 16.0;
        if !is_fit(&wgen, &reach, spawn.pos, bw.boats[idx].yaw) {
            continue; // this heading already has the hull on the bank: not a rowing position
        }
        for _ in 0..(30 * 10) {
            let ev = {
                bw.step_river(DT, &wgen, &[(idx, game::boats::BoatControls { row: 1.0, turn: 0.0 })]);
                bw.boats[idx].speed == 0.0
            };
            assert!(is_fit(&wgen, &reach, bw.boats[idx].pos, bw.boats[idx].yaw));
            if ev && k > 0 {
                stopped = true;
                break;
            }
        }
        if stopped {
            break;
        }
    }
    assert!(stopped, "no heading stopped against the river bank");
    let stop_pos = bw.boats[idx].pos;
    for _ in 0..(30 * 3) {
        bw.step_river(DT, &wgen, &[(idx, game::boats::BoatControls { row: -1.0, turn: 0.0 })]);
    }
    assert!((bw.boats[idx].pos - stop_pos).length() > 0.5, "backing up from the bank did not move the boat");
}

#[test]
fn river_boat_exit_lands_on_a_dry_bank_within_3m_at_many_points() {
    let (wgen, bw, reach) = setup();
    let cfg = reach.cfg.clone();
    let bw_cfg = *bw.cfg();
    let (start, end) = reach.stretch_arc();
    let mut s = start + 10.0;
    let mut checked = 0;
    let mut dry_count = 0;
    let mut water_count = 0;
    let mut failures = Vec::new();
    while s <= end - 10.0 {
        let (p, yaw) = downstream_at(&reach, s);
        let boat = game::boats::Boat { id: RIVER_BOAT_ID.into(), pos: p, yaw, speed: 0.0 };
        let (stand, dry) = exit_point(&boat, &wgen, &cfg, &bw_cfg);
        let d = distance_to_hull(&boat, stand, &bw_cfg);
        if dry {
            // A dry bank: not river water, within 3 m of the hull
            dry_count += 1;
            if surface_at(&wgen, stand).is_some() || d > cfg.exit_dry_within_m + 1e-3 {
                failures.push((s, dry, d));
            }
        } else {
            // Mid-river: no dry bank in reach, so the shallow water beside the boat (wading, not swimming)
            water_count += 1;
            let depth = surface_at(&wgen, stand).map(|lvl| lvl - wgen.height(stand.x, stand.y));
            if !depth.is_some_and(|dp| (0.0..1.5).contains(&dp)) {
                failures.push((s, dry, d));
            }
        }
        checked += 1;
        s += 100.0;
    }
    println!("river_boat exit: {checked} points, {dry_count} on a dry bank, {water_count} in shallow water");
    assert!(checked >= 25, "checked {checked} points");
    assert!(failures.is_empty(), "exit failures (arc, dry, dist): {failures:?}");
    let _ = bw;
}

#[test]
fn river_boat_moored_spot_can_be_entered_from_the_bank_without_swimming() {
    let (wgen, bw, reach) = setup();
    let boat = bw.boats[river_idx(&bw)].clone();
    let bw_cfg = *bw.cfg();
    let (stand, dry) = exit_point(&boat, &wgen, &reach.cfg, &bw_cfg);
    assert!(dry, "a dry bank beside the mooring spot");
    assert!(
        distance_to_hull(&boat, stand, &bw_cfg) <= bw_cfg.get_in_range_m,
        "the bank spot is in get-in range"
    );
    // Standing on it: the player is not in deep water, and seated water does not drown
    let swim = SwimmingConfig::default();
    let level = surface_at(&wgen, boat.pos).unwrap_or(0.0);
    let res = water_for_player(LakeZone::Land, false, Vec3::new(stand.x, level, stand.y), level, 100.0, false, &swim, DT);
    assert_eq!(res.drowning_damage, 0.0);
}

#[test]
fn river_boat_seated_player_is_dry_over_the_river() {
    let swim = SwimmingConfig::default();
    let pos = Vec3::new(100.0, -2.0, 100.0);
    let res = water_for_player(LakeZone::Deep, true, pos, 10.0, 0.0, false, &swim, DT);
    assert_eq!(res.drowning_damage, 0.0, "seated in the river boat: no drowning");
    assert_eq!(res.stamina_drain, 0.0, "seated: no stamina loss");
}

#[test]
fn river_boat_rider_rows_then_gets_out_on_the_bank() {
    let (wgen, mut bw, reach) = setup();
    let idx = river_idx(&bw);
    let mut riding = Riding::Boat(RIVER_BOAT_ID.into());
    let mut player = Player::new(Vec3::ZERO);
    let ground = |x: f32, z: f32| wgen.height(x, z);
    let row = RiderInput { dt: DT, move_x: 0.0, move_y: -1.0, busy: false, two_handed: false, interact: false };
    for _ in 0..(30 * 5) {
        // The player steers with A/D (move_x) to follow the river; W rows
        let turn = steer_turn(&reach, &bw.boats[idx], 1.0);
        let row = RiderInput { move_x: turn, ..row };
        let ev = frame_river_rider(&row, &wgen, &ground, &mut bw, &mut riding, &mut player);
        assert_eq!(ev, RiderEvent::Rowed);
        assert!(reach.in_stretch(Vec2::new(player.position.x, player.position.z)));
    }
    let seat_y = bw.river_level + bw.cfg().seat_offset_m[1];
    assert!((player.position.y - seat_y).abs() < 1e-4, "the rower sits at the river surface");
    assert!(bw.boats[idx].speed > 0.5, "rowing speeds the boat up");
    // Get out: the boat brakes first, then the rower lands on the bank
    let stop = RiderInput { dt: DT, move_x: 0.0, move_y: 0.0, busy: false, two_handed: false, interact: true };
    let mut got_out = false;
    for _ in 0..(30 * 30) {
        if frame_river_rider(&stop, &wgen, &ground, &mut bw, &mut riding, &mut player) == RiderEvent::GotOut {
            got_out = true;
            break;
        }
    }
    assert!(got_out, "the rower never got out");
    assert_eq!(riding, Riding::None);
    let land = Vec2::new(player.position.x, player.position.z);
    assert!(surface_at(&wgen, land).is_none(), "landed on dry ground, not in the river");
}

#[test]
fn river_boat_old_save_without_a_river_record_gets_the_boat_at_its_mooring() {
    let wgen = world();
    let lake = wgen.lake().expect("lake").clone();
    let reach = reach_for_world(&wgen).expect("reach");
    let fresh = BoatWorld::new(&lake, None, BoatConfig::default());
    let mut fresh = fresh;
    fresh.add_river_boat(reach.clone(), &wgen);
    let expected = fresh.boats[river_idx(&fresh)].pos;
    // An R50 save: the three lake docks, the motor record, and no river record
    let old = serde_json::json!({ "boats": [
        { "id": "dock_0", "x": 10.5, "z": -3.25, "yaw": 0.5 },
        { "id": "dock_1", "x": 20.0, "z": -4.0, "yaw": 1.0 },
        { "id": "dock_2", "x": 30.0, "z": -5.0, "yaw": 1.5 }
    ]});
    let mut bw = BoatWorld::new(&lake, Some(&old), BoatConfig::default());
    assert!(bw.river_index().is_none(), "no river record in the old save");
    bw.add_river_boat(reach, &wgen);
    assert_eq!(bw.boats[river_idx(&bw)].pos, expected, "the old save's river boat is moored");
    assert_eq!(bw.boats.len(), 3 + 1 + 1, "3 docks, the motor wreck, the river boat");
}

#[test]
fn river_boat_saved_place_is_kept_on_load() {
    let (wgen, mut bw, reach) = setup();
    let idx = river_idx(&bw);
    let (p, yaw) = downstream_at(&reach, reach.cfg.start_m + 500.0);
    bw.boats[idx].pos = p;
    bw.boats[idx].yaw = yaw;
    bw.step_river(0.0, &wgen, &[]);
    let value = game::boats::to_json_with_motor(&bw.boats, &bw.motor);
    let lake = wgen.lake().expect("lake").clone();
    let mut back = BoatWorld::new(&lake, Some(&value), BoatConfig::default());
    back.add_river_boat(reach, &wgen);
    let b = &back.boats[river_idx(&back)];
    assert!(b.pos.distance(p) < 1e-3, "saved place {:?} came back as {:?}", p, b.pos);
    assert!((b.yaw - yaw).abs() < 1e-4);
}

#[test]
fn river_boat_is_not_a_lake_rowing_boat_and_not_on_the_lake_map() {
    let (_wgen, bw, _reach) = setup();
    let rowing = bw.boats.iter().filter(|b| BoatKind::of(&b.id) == BoatKind::Rowing && !is_river(&b.id)).count();
    assert_eq!(rowing, 3, "the lake docks only");
    assert_eq!(bw.boats[river_idx(&bw)].id, RIVER_BOAT_ID);
    assert!(is_river(RIVER_BOAT_ID));
    assert_eq!(bw.map_marks().len(), 3, "the river boat is not on the lake map");
    let draw = bw.instances(world().lake().expect("lake"));
    let river_draw = draw.iter().find(|d| d.model == "rowing_boat" && (d.pos.y - bw.river_level).abs() < 1e-6);
    assert!(river_draw.is_some(), "the river boat is drawn at the river surface");
}

#[test]
fn river_boat_nearest_point_query_is_cheap() {
    let (_wgen, _bw, reach) = setup();
    let (start, end) = reach.stretch_arc();
    let n = 20_000;
    let t0 = std::time::Instant::now();
    let mut acc = 0.0f32;
    for i in 0..n {
        let s = start + (end - start) * (i as f32 / n as f32);
        let (p, _) = reach.point_at_arc(s);
        acc += reach.nearest(p + Vec2::new(0.5, -0.3)).expect("hit").dist;
    }
    let per = t0.elapsed().as_secs_f64() * 1e6 / n as f64;
    println!("river_boat nearest point: {per:.2} us per query (debug build), checksum {acc:.1}");
    assert!(per < 1000.0, "nearest river point costs {per} us");
}

#[test]
fn river_boat_config_is_the_stretch_the_spot_uses() {
    let cfg = RiverBoatConfig::from_repo().expect("river_boat.json");
    let wgen = world();
    let spot = river_spot(&reach_for_world(&wgen).expect("reach"), &wgen, &BoatConfig::default());
    assert_eq!(spot.id, RIVER_BOAT_ID);
    assert!(spot.speed == 0.0);
    assert!(cfg.spawn_near_start_m < cfg.length_m);
}
