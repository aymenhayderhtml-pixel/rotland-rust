use super::*;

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
