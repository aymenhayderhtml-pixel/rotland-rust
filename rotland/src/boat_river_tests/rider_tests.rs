use game::boats::RIVER_BOAT_ID;
use game::{Player, Riding};
use glam::Vec3;

use crate::boat_ride::{RiderEvent, RiderInput};
use crate::boat_river::surface_at;
use crate::boat_river_ride::frame_river_rider;

use super::*;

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
