//! The rider on the saddle and the saddle on the tamed horse (R52-07b). Both follow the horse's
//! `saddle` joint every frame, so the rider moves with the gait and the saddle stays on the back.

use engine::Gpu;
use glam::{Mat4, Vec3};
use humanoid::ride_anim::{RIDE_MOUNT, ride_clip_for};
use crate::horse_ride::RidePhase;

use super::super::state::{ActorsState, RenderState};

/// The rider's body matrix and rider clip while the player is on the owner's horse, else `None`.
/// The clip follows the horse's gait (walk, trot, gallop, or idle when it stands still).
pub(super) fn rider_seat(actors: &ActorsState) -> Option<(Mat4, &'static str)> {
    let view = actors.horses.as_ref()?;
    let saddle = view.saddle_world()?;
    let seat = crate::horse_ride::rider_world(saddle, &view.sim.ride_cfg);
    // While climbing on (R52-10), the rider is on the saddle playing the mount clip
    if let RidePhase::Mounting(_) = view.sim.ride_phase {
        return Some((seat, RIDE_MOUNT));
    }
    actors.riding.horse_id()?;
    Some((seat, ride_clip_for(&view.sim.tamed_draw_clip)))
}

/// Places the `horse_saddle` model on the tamed horse's `saddle` joint, while the horse is saddled.
/// Wild horses have no saddle.
pub(super) fn saddle_parts(
    gpu: &Gpu,
    render: &mut RenderState,
    actors: &ActorsState,
    beds: &mut Vec<crate::props::Placed>,
) {
    let (Some(view), Some(pack)) = (actors.horses.as_ref(), render.pack.as_ref()) else {
        return;
    };
    if !view.sim.care.saddled {
        return;
    }
    let Some(saddle) = view.saddle_world() else {
        return;
    };
    if let Some(slot) = render.library.get(&gpu.device, pack, "horse_saddle", false) {
        let mut placed = render.library.place(slot, Vec3::ZERO, 0.0, 1.0);
        placed.centre = saddle.transform_point3(Vec3::ZERO);
        placed.matrix = saddle;
        beds.push(placed);
    }
}
