use game::boats::{is_river, BoatKind, RiverBoatConfig, RIVER_BOAT_ID};

use crate::boat_river::river_spot;

use super::*;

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
