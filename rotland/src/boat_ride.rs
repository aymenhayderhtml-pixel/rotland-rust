//! Riding a rowing boat: who may get in, where the rower sits, the rowing controls, and getting out (R49-06b).
//! Pure helpers plus one per-frame step. The app passes in the controls, the lake and the player.

use game::boats::{
    Boat, BoatConfig, BoatControls, BoatKind, GetOutSpot, MOTOR_BOAT_ID, MotorState, can_get_in, float_y,
    get_out_spot, weapon_allowed_in_boat,
};
use game::{Player, Riding};
use glam::{Vec2, Vec3};
use world::LakeLayout;

use crate::boat_world::BoatWorld;

/// The boat must be nearly still before the rower climbs out.
// new: DECISIONS 2026-11-29 (get out only when the boat is almost stopped)
pub const EXIT_MAX_SPEED_MPS: f32 = 0.3;
/// Lift above the ground when the rower stands on a dock or dry spot after getting out.
// new: DECISIONS 2026-11-29 (same lift as the car exit in frame_actors_move)
const GET_OUT_LIFT_M: f32 = 0.1;

/// What the rider step did this frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RiderEvent {
    /// Not in a boat: nothing to do.
    NotRiding,
    /// Rowed this frame; the player sits in the boat.
    Rowed,
    /// The rower climbed out this frame.
    GotOut,
    /// Get-out pressed while the boat still moves.
    ExitRefused,
}

/// Rowing controls from the player's movement keys. W rows forward, A/D turn (the same signs as the
/// car: throttle is `-move.y`, steer is `move.x`). Busy hands (aim, swing) stop rowing. A two-handed
/// weapon does not stop rowing: it simply cannot be used (owner rule, R49-10).
pub fn rower_controls(move_x: f32, move_y: f32, busy: bool, two_handed: bool) -> BoatControls {
    if busy && !two_handed {
        return BoatControls::default();
    }
    BoatControls {
        row: -move_y,
        turn: move_x,
    }
}

/// The riding state after a get-in request. None when the player already rides something.
pub fn riding_after_enter(current: &Riding, boat_id: &str) -> Option<Riding> {
    match current {
        Riding::None => Some(Riding::Boat(boat_id.to_string())),
        _ => None,
    }
}

/// Where the rower sits: the boat's seat offset (right, up, forward) at the water line.
pub fn seat_position(boat: &Boat, cfg: &BoatConfig, water_y: f32) -> Vec3 {
    let fwd = boat.forward();
    let right = Vec2::new(-fwd.y, fwd.x);
    let xz = boat.pos + right * cfg.seat_offset_m[0] + fwd * cfg.seat_offset_m[2];
    Vec3::new(xz.x, water_y + cfg.seat_offset_m[1], xz.y)
}

/// The rower faces the stern, so the boat's yaw turned half a turn.
pub fn rower_yaw(boat: &Boat) -> f32 {
    boat.yaw + std::f32::consts::PI
}

/// True when the player may get into this boat. Rowing boats always; the motor boat only once repaired
/// (a wreck cannot be entered, with or without fuel; a broken engine can still be entered).
pub fn get_in_allowed(boat: &Boat, motor: &MotorState) -> bool {
    match BoatKind::of(&boat.id) {
        BoatKind::Rowing => true,
        BoatKind::Motor => motor.repaired,
    }
}

/// Nearest boat the player can climb into, by index. Uses the same rules as `can_get_in`.
pub fn nearest_in_reach(
    boats: &[Boat],
    lake: &LakeLayout,
    player_xz: Vec2,
    cfg: &BoatConfig,
    motor: &MotorState,
) -> Option<usize> {
    let zone = lake.zone_at(player_xz);
    let on_dock = game::swimming::is_on_dock(lake, player_xz);
    boats
        .iter()
        .enumerate()
        .filter(|(_, b)| get_in_allowed(b, motor) && can_get_in(b, player_xz, zone, on_dock, cfg))
        .min_by(|(_, a), (_, b)| {
            let da = a.pos.distance_squared(player_xz);
            let db = b.pos.distance_squared(player_xz);
            da.total_cmp(&db)
        })
        .map(|(i, _)| i)
}

/// True when a two-handed weapon is in hand while rowing: no rowing and no swing.
pub fn weapon_blocks_in_boat(riding: &Riding, two_handed: bool) -> bool {
    riding.boat_id().is_some() && !weapon_allowed_in_boat(two_handed)
}

/// Where the player lands on getting out, as a world position.
pub fn exit_position(spot: GetOutSpot, lake: &LakeLayout, ground: &dyn Fn(f32, f32) -> f32) -> Vec3 {
    match spot {
        GetOutSpot::Dock(p) | GetOutSpot::Dry(p) => {
            Vec3::new(p.x, ground(p.x, p.y) + GET_OUT_LIFT_M, p.y)
        }
        GetOutSpot::Water(p) => Vec3::new(p.x, float_y(lake), p.y),
    }
}

/// What the rower asks for this frame: rowing controls, or getting out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RowCommand {
    pub controls: BoatControls,
    pub want_exit: bool,
}

/// One frame of riding. Moves the boat with the command, seats the player, or gets the rower out
/// when `want_exit` is set and the boat is slow enough.
pub fn step_rider(
    dt: f32,
    cmd: RowCommand,
    lake: &LakeLayout,
    ground: &dyn Fn(f32, f32) -> f32,
    boats: &mut BoatWorld,
    riding: &mut Riding,
    player: &mut Player,
) -> RiderEvent {
    let RowCommand { controls, want_exit } = cmd;
    let Some(id) = riding.boat_id().map(str::to_string) else {
        return RiderEvent::NotRiding;
    };
    let Some(idx) = boats.boats.iter().position(|b| b.id == id) else {
        *riding = Riding::None;
        return RiderEvent::NotRiding;
    };
    let cfg = *boats.cfg();
    if want_exit {
        let boat = &boats.boats[idx];
        if boat.speed.abs() > EXIT_MAX_SPEED_MPS {
            // Still moving: brake (no rowing) so the boat can stop, else the exit never comes (R49-10)
            boats.step(dt, lake, &[(idx, BoatControls::default())]);
            return RiderEvent::ExitRefused;
        }
        let spot = get_out_spot(boat, lake, &cfg);
        player.position = exit_position(spot, lake, ground);
        player.velocity = Vec3::ZERO;
        *riding = Riding::None;
        return RiderEvent::GotOut;
    }
    boats.step(dt, lake, &[(idx, controls)]);
    let boat = &boats.boats[idx];
    player.position = seat_position(boat, &cfg, float_y(lake));
    player.yaw = rower_yaw(boat);
    player.velocity = Vec3::ZERO;
    RiderEvent::Rowed
}

/// What the player asked for this frame, from keys and the held weapon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RiderInput {
    pub dt: f32,
    /// Movement keys: `move_x` turns (A/D), `move_y` rows (W is negative, as in the car).
    pub move_x: f32,
    pub move_y: f32,
    /// Aiming or swinging: the rower lets go of the oars.
    pub busy: bool,
    /// A two-handed weapon is in hand: no rowing and no swing.
    pub two_handed: bool,
    /// E pressed this frame (get out when riding).
    pub interact: bool,
}

/// Runs one frame of riding: the trip test (`BoatWorld::trip`) steers itself, otherwise the keys do.
/// Does nothing when no boat list or no lake exists.
pub fn frame_rider(
    input: &RiderInput,
    lake: Option<&LakeLayout>,
    ground: &dyn Fn(f32, f32) -> f32,
    boats: Option<&mut BoatWorld>,
    riding: &mut Riding,
    player: &mut Player,
    env: crate::boat_world::motor_rider::MotorEnv,
) -> RiderEvent {
    let (Some(lake), Some(bw)) = (lake, boats) else {
        return RiderEvent::NotRiding;
    };
    if riding.boat_id() == Some(MOTOR_BOAT_ID) {
        // `--boat=motortrip` steers the keys itself (R50-06b2); otherwise the player's keys drive
        let trip_keys = if bw.trip { crate::boat_trip::motor_trip::trip_keys(input, bw, lake) } else { None };
        let used = trip_keys.as_ref().unwrap_or(input);
        let ev = crate::boat_world::motor_rider::frame_motor_rider(used, lake, ground, bw, riding, player, env);
        if ev == RiderEvent::GotOut && bw.trip {
            bw.trip = false;
            log::info!("boat trip: out (fuel left {:.2} l of {:.0} l)", bw.motor.fuel, bw.motor_cfg().tank_litres);
        }
        return ev;
    }
    if bw.trip && riding.is_none() && let Some(first) = bw.boats.first() {
        *riding = Riding::Boat(first.id.clone());
        log::info!("--boat=trip: stage seated");
    }
    let mut controls = rower_controls(input.move_x, input.move_y, input.busy, input.two_handed);
    let mut want_exit = input.interact;
    if bw.trip
        && let Some(id) = riding.boat_id()
        && let Some(boat) = bw.boats.iter().find(|b| b.id == id)
        && let Some(target) = crate::boat_trip::trip_target(lake)
    {
        if crate::boat_trip::trip_arrived(boat, target) {
            controls = BoatControls::default();
            want_exit = true;
        } else {
            controls = crate::boat_trip::trip_controls(boat, target);
            want_exit = false;
        }
    }
    let cmd = RowCommand { controls, want_exit };
    let ev = step_rider(input.dt, cmd, lake, ground, bw, riding, player);
    if ev == RiderEvent::GotOut && bw.trip {
        bw.trip = false;
        log::info!("--boat=trip: stage out (on the far shore)");
    }
    ev
}

/// Gets the rower out at once (death or knockdown). Uses the same landing spot as a normal exit.
pub fn eject(
    lake: Option<&LakeLayout>,
    ground: &dyn Fn(f32, f32) -> f32,
    boats: Option<&BoatWorld>,
    riding: &mut Riding,
    player: &mut Player,
) {
    let Some(id) = riding.boat_id().map(str::to_string) else {
        return;
    };
    if let (Some(lake), Some(bw)) = (lake, boats)
        && let Some(boat) = bw.boats.iter().find(|b| b.id == id)
    {
        let spot = get_out_spot(boat, lake, bw.cfg());
        player.position = exit_position(spot, lake, ground);
        player.velocity = Vec3::ZERO;
    }
    *riding = Riding::None;
}

/// Chase camera (eye, target) while the player rows; None when not in a boat.
pub fn chase_camera_for(
    riding: &Riding,
    boats: Option<&BoatWorld>,
    lake: Option<&LakeLayout>,
) -> Option<(Vec3, Vec3)> {
    let id = riding.boat_id()?;
    let bw = boats?;
    let lake = lake?;
    let boat = bw.boats.iter().find(|b| b.id == id)?;
    let water = bw.float_for(boat, lake);
    if BoatKind::of(&boat.id) == BoatKind::Motor {
        return Some(crate::boat_world::motor_rider::chase_camera(boat, bw, water));
    }
    Some(game::boats::chase_camera(boat, bw.cfg(), water))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boat(id: &str, x: f32, z: f32, speed: f32) -> Boat {
        Boat { id: id.into(), pos: Vec2::new(x, z), yaw: 0.0, speed }
    }

    #[test]
    fn boat_rider_enter_from_none_gives_boat_and_car_refuses() {
        assert_eq!(
            riding_after_enter(&Riding::None, "dock_0"),
            Some(Riding::Boat("dock_0".into()))
        );
        assert_eq!(riding_after_enter(&Riding::Car("c1".into()), "dock_0"), None);
        assert_eq!(riding_after_enter(&Riding::Boat("dock_1".into()), "dock_0"), None);
    }

    #[test]
    fn boat_rider_controls_row_turn_and_stop_when_busy() {
        let c = rower_controls(0.5, -1.0, false, false);
        assert_eq!(c.row, 1.0, "W (move.y -1) rows forward");
        assert_eq!(c.turn, 0.5);
        assert_eq!(rower_controls(0.0, -1.0, true, false), BoatControls::default());
        // A two-handed weapon never stops the rowing (it just cannot be used)
        assert_eq!(rower_controls(0.0, -1.0, false, true).row, 1.0);
        assert_eq!(rower_controls(0.0, -1.0, true, true).row, 1.0);
    }

    #[test]
    fn boat_rider_weapon_blocks_only_two_handed_while_rowing() {
        let boat_riding = Riding::Boat("dock_0".into());
        assert!(weapon_blocks_in_boat(&boat_riding, true));
        assert!(!weapon_blocks_in_boat(&boat_riding, false));
        assert!(!weapon_blocks_in_boat(&Riding::None, true));
    }

    #[test]
    fn boat_rider_seat_faces_stern_and_sits_above_water() {
        let cfg = BoatConfig::default();
        let b = boat("dock_0", 5.0, 5.0, 0.0);
        let seat = seat_position(&b, &cfg, 3.0);
        assert!((seat.y - (3.0 + cfg.seat_offset_m[1])).abs() < 1e-5);
        let fwd = b.forward();
        let facing = game::yaw_forward(rower_yaw(&b));
        let fwd3 = Vec3::new(fwd.x, 0.0, fwd.y);
        assert!(facing.dot(fwd3) < -0.99, "rower looks back over the stern");
    }

    #[test]
    fn boat_rider_exit_refused_while_boat_moves() {
        let lake = test_lake();
        let mut boats = BoatWorld::new(&lake, None, BoatConfig::default());
        boats.boats[0].speed = 2.0;
        let id = boats.boats[0].id.clone();
        let mut riding = Riding::Boat(id);
        let mut player = Player::new(Vec3::ZERO);
        let cmd = RowCommand { controls: BoatControls::default(), want_exit: true };
        let ev = step_rider(1.0 / 30.0, cmd, &lake, &|_, _| 0.0, &mut boats, &mut riding, &mut player);
        assert_eq!(ev, RiderEvent::ExitRefused);
        assert!(riding.boat_id().is_some());
    }

    #[test]
    fn boat_rider_exit_brakes_until_the_boat_can_be_left() {
        // R49-10: the trip asks to get out while the boat still moves; it must slow down
        // and then let the rower out (before, the speed never fell and the exit was refused forever).
        let lake = test_lake();
        let mut boats = BoatWorld::new(&lake, None, BoatConfig::default());
        boats.boats[0].speed = 2.5;
        let id = boats.boats[0].id.clone();
        let mut riding = Riding::Boat(id);
        let mut player = Player::new(Vec3::ZERO);
        let cmd = RowCommand { controls: BoatControls::default(), want_exit: true };
        let mut got_out = false;
        for _ in 0..(30 * 10) {
            if step_rider(1.0 / 30.0, cmd, &lake, &|_, _| 0.0, &mut boats, &mut riding, &mut player)
                == RiderEvent::GotOut
            {
                got_out = true;
                break;
            }
        }
        assert!(got_out, "rower never got out, speed {}", boats.boats[0].speed);
    }

    #[test]
    fn boat_rider_nearest_in_reach_is_none_far_away() {
        let lake = test_lake();
        let cfg = BoatConfig::default();
        let boats = vec![boat("far", 100_000.0, 100_000.0, 0.0)];
        assert_eq!(nearest_in_reach(&boats, &lake, Vec2::ZERO, &cfg, &MotorState::default()), None);
    }

    #[test]
    fn boat_rider_seated_in_deep_water_is_dry() {
        let cfg = game::swimming::SwimmingConfig::default();
        let pos = Vec3::new(100.0, 10.0, 100.0);
        // Standing in deep water with no stamina would drown.
        let base = game::swimming::evaluate_water(pos, world::LakeZone::Deep, 12.0, 0.0, false, &cfg, 1.0 / 30.0);
        assert!(base.drowning_damage > 0.0);
        let zone = game::riding_water::swim_zone_for_seated(world::LakeZone::Deep, true);
        let seated = game::riding_water::seated_water_result(zone, true, base);
        assert_eq!(zone, world::LakeZone::Land);
        assert_eq!(seated.drowning_damage, 0.0);
        assert_eq!(seated.stamina_drain, 0.0);
        assert_eq!(seated.float_y, None);
        assert!(!seated.disarm_weapons);
        assert_eq!(seated.speed_multiplier, 1.0);
    }

    fn test_lake() -> LakeLayout {
        let wgen = world::WorldGenerator::from_data_dir(42, paths::repo_path("data")).unwrap();
        wgen.lake().unwrap().clone()
    }
}
