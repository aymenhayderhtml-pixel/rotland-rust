//! Riding the river boat (R50-08): the rowing keys on the stretch, the seat, and getting out on the
//! nearest dry bank (or the water beside the boat). Lake riding stays in `boat_ride.rs`.

use game::boats::{BoatControls, RIVER_BOAT_ID};
use game::{Player, Riding};
use glam::Vec3;
use world::WorldGenerator;

use crate::boat_ride::{EXIT_MAX_SPEED_MPS, RiderEvent, RiderInput, rower_controls, rower_yaw, seat_position};
use crate::boat_river::exit_point;
use crate::boat_world::BoatWorld;

/// Lift above the ground when the rower stands on a dry bank after getting out (same as the lake exit).
// new: DECISIONS 2026-11-29 (same lift as the car exit in frame_actors_move)
const GET_OUT_LIFT_M: f32 = 0.1;

/// True when the player rides the river boat.
pub fn is_river_ride(riding: &Riding) -> bool {
    riding.boat_id() == Some(RIVER_BOAT_ID)
}

/// Where the rower lands when getting out (or when ejected): the dry bank, else the water beside the boat.
/// None when the river boat or its stretch is missing.
pub fn river_exit_position(bw: &BoatWorld, wgen: &WorldGenerator, ground: &dyn Fn(f32, f32) -> f32) -> Option<Vec3> {
    let idx = bw.river_index()?;
    let reach = bw.river.as_ref()?;
    let (p, dry) = exit_point(&bw.boats[idx], wgen, &reach.cfg, bw.cfg());
    if dry {
        Some(Vec3::new(p.x, ground(p.x, p.y) + GET_OUT_LIFT_M, p.y))
    } else {
        Some(Vec3::new(p.x, bw.river_level, p.y))
    }
}

/// One frame of riding the river boat: rows it, seats the rower, or gets the rower out when `interact`
/// is pressed and the boat is nearly still (it brakes first). Returns `NotRiding` when not in it.
pub fn frame_river_rider(
    input: &RiderInput,
    wgen: &WorldGenerator,
    ground: &dyn Fn(f32, f32) -> f32,
    bw: &mut BoatWorld,
    riding: &mut Riding,
    player: &mut Player,
) -> RiderEvent {
    let Some(idx) = bw.river_index() else {
        *riding = Riding::None;
        return RiderEvent::NotRiding;
    };
    if bw.river.is_none() {
        *riding = Riding::None;
        return RiderEvent::NotRiding;
    }
    if input.interact {
        if bw.boats[idx].speed.abs() > EXIT_MAX_SPEED_MPS {
            bw.step_river(input.dt, wgen, &[(idx, BoatControls::default())]);
            return RiderEvent::ExitRefused;
        }
        if let Some(pos) = river_exit_position(bw, wgen, ground) {
            player.position = pos;
        }
        player.velocity = Vec3::ZERO;
        *riding = Riding::None;
        return RiderEvent::GotOut;
    }
    let controls = rower_controls(input.move_x, input.move_y, input.busy, input.two_handed);
    bw.step_river(input.dt, wgen, &[(idx, controls)]);
    let cfg = *bw.cfg();
    let boat = &bw.boats[idx];
    player.position = seat_position(boat, &cfg, bw.river_level);
    player.yaw = rower_yaw(boat);
    player.velocity = Vec3::ZERO;
    RiderEvent::Rowed
}

/// Gets the river rower out at once (death or knockdown), on the same landing spot as a normal exit.
pub fn eject_river(
    wgen: &WorldGenerator,
    ground: &dyn Fn(f32, f32) -> f32,
    bw: &BoatWorld,
    riding: &mut Riding,
    player: &mut Player,
) {
    if let Some(pos) = river_exit_position(bw, wgen, ground) {
        player.position = pos;
        player.velocity = Vec3::ZERO;
    }
    *riding = Riding::None;
}
