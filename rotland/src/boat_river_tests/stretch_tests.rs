use game::boats::distance_to_hull;

use crate::boat_river::{exit_point, surface_at};

use super::*;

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
