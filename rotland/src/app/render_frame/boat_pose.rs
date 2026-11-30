//! The seated rower and the two rowing oars for one frame (R49-06b).
//! The rower sits in the boat facing the stern and plays `BOAT_ROW_CLIP`; the oars turn about their rowlocks.

use std::f32::consts::{PI, TAU};

use engine::Gpu;
use glam::{Mat4, Vec3};
use game::boats::BoatKind;
use humanoid::boat_anim::{BOAT_MOTOR_CLIP, BOAT_ROW_CLIP};

use super::super::state::{ActorsState, RenderState, WorldState};
use crate::boat_world::BoatWorld;
use crate::boat_world::motor_rider::seat_and_yaw;

/// Oar sweep either side of square, at full rowing (rad).
// new: DECISIONS 2026-11-29 (oar sweep about 20 degrees either way)
const OAR_SWING_RAD: f32 = 0.35;
/// One stroke: the seated clip loops every 2.0 s (`poses_boat.py`, checked by humanoid's boat_anim test).
// data: poses_boat.py boat_row length 2.0
const STROKE_PERIOD_S: f32 = 2.0;
/// Rowlock pivot, along the boat from the hull centre (toward the stern). Model: rowing_boat.py oarlocks.
// data: rowing_boat.py oar pivots y = -0.45
const OARLOCK_ALONG_M: f32 = -0.45;
/// Rowlock pivot height above the water line.
// new: DECISIONS 2026-11-29 (rowlock tops about half a metre above the water)
const OARLOCK_UP_M: f32 = 0.5;
/// Speed (m/s) above which the boat counts as rowing and the oars stroke.
// new: DECISIONS 2026-11-29 (the oars move only while the boat moves)
const ROWING_SPEED_MPS: f32 = 0.05;

/// Where the driver or rower sits this frame, and the clip they play there.
pub(super) struct RowerSeat {
    pub world: Mat4,
    pub clip: &'static str,
}

/// The rower's world matrix, or None when the player is not in a boat.
pub(super) fn rower_seat(
    actors: &ActorsState,
    world: &WorldState,
) -> Option<RowerSeat> {
    let id = actors.riding.boat_id()?;
    let bw: &BoatWorld = actors.boats.as_ref()?;
    let lake = world.world_gen.as_ref()?.lake()?;
    let boat = bw.boats.iter().find(|b| b.id == id)?;
    let (seat, yaw) = seat_and_yaw(boat, bw, bw.float_for(boat, lake));
    // The motor driver holds the tiller (faces the bow); the rower plays the rowing stroke
    let clip = match BoatKind::of(&boat.id) {
        BoatKind::Motor => BOAT_MOTOR_CLIP,
        BoatKind::Rowing => BOAT_ROW_CLIP,
    };
    Some(RowerSeat {
        world: Mat4::from_translation(seat) * Mat4::from_rotation_y(yaw),
        clip,
    })
}

/// Seats the driver or rower on the car seat machinery, playing the seat's clip.
pub(super) fn drive_seat_clip(animator: &mut humanoid::HumanoidAnimator, clip: &'static str) {
    animator.set_car_sit_clip(clip);
    animator.set_car(true, 0.0, false);
}

/// Oar angle (rad) about the rowlock at `play_time`. Zero when the boat is still.
pub(super) fn oar_swing(rowing: bool, play_time: f64) -> f32 {
    if !rowing {
        return 0.0;
    }
    let phase = (play_time as f32) * TAU / STROKE_PERIOD_S;
    phase.sin() * OAR_SWING_RAD
}

/// Places the two `rowing_oar` models in every boat, each turned about its rowlock.
pub(super) fn oar_parts(
    gpu: &Gpu,
    render: &mut RenderState,
    actors: &ActorsState,
    world: &WorldState,
    play_time: f64,
    beds: &mut Vec<crate::props::Placed>,
) {
    let (Some(bw), Some(lake), Some(pack)) = (
        actors.boats.as_ref(),
        world.world_gen.as_ref().and_then(|g| g.lake()),
        render.pack.as_ref(),
    ) else {
        return;
    };
    let cfg = bw.cfg();
    let riding = actors.riding.boat_id();
    for boat in &bw.boats {
        // The motor boat has no oars (R50-06a)
        if game::boats::BoatKind::of(&boat.id) == game::boats::BoatKind::Motor {
            continue;
        }
        let water = bw.float_for(boat, lake);
        let rowing = riding == Some(boat.id.as_str()) && boat.speed.abs() > ROWING_SPEED_MPS;
        let swing = oar_swing(rowing, play_time);
        let fwd = boat.forward();
        let (fx, fz) = (fwd.x, fwd.y);
        let yaw = boat.yaw;
        for side in [1.0f32, -1.0] {
            // Boat right is (cos yaw, -sin yaw) on XZ; `side` picks starboard or port.
            let right = Vec3::new(yaw.cos(), 0.0, -yaw.sin()) * side;
            let along = Vec3::new(fx, 0.0, fz) * OARLOCK_ALONG_M;
            let pivot = Vec3::new(boat.pos.x, water + OARLOCK_UP_M, boat.pos.y)
                + right * cfg.hull_half_width_m
                + along;
            // A starboard oar's loom points along +X (its blade out to the right); port turns half a turn.
            let base = if side > 0.0 { yaw } else { yaw + PI };
            if let Some(slot) = render.library.get(&gpu.device, pack, "rowing_oar", false) {
                beds.push(render.library.place(slot, pivot, base + swing, 1.0));
            }
        }
    }
}
