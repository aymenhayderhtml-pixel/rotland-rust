use super::*;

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
