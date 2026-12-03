//! The rider on the saddle and the saddle on the tamed horse (R52-07b). Both follow the horse's
//! `saddle` joint every frame, so the rider moves with the gait and the saddle stays on the back.

use engine::Gpu;
use glam::{Mat4, Vec3};
use game::WeaponKind;
use humanoid::LayerId;
use humanoid::ride_anim::{RIDE_MOUNT, ride_clip_for, ride_upper_clip_for};
use crate::horse_ride::RidePhase;

use super::super::state::{ActorsState, PlaySide, RenderState};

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

/// The upper-body clip for a shot or a swing from the saddle (R53-08), or `None`. The seated clip stays
/// on the base layer. A gun counts as active while it is held; a melee weapon while the Action layer plays.
pub(super) fn upper_clip(actors: &ActorsState, play: &PlaySide, just_fired: bool) -> Option<&'static str> {
    // A gun is the one held in the play state (guns are not in the melee combat state, R53-11)
    let gun = play.play.as_ref().and_then(|pl| pl.gun.as_ref());
    let melee = actors.combat.as_ref().and_then(|c| c.weapon_def()).filter(|w| w.kind != WeaponKind::Gun);
    let is_gun = gun.is_some();
    let kind = if is_gun {
        "gun"
    } else if melee.is_some() {
        "melee"
    } else {
        ""
    };
    // A procedural swing (melee_2h) runs on the action, not on the Action layer, so check both
    let (aimed, swinging) = actors.player_visual.as_ref().map_or((false, false), |v| {
        let swinging = v.animator.is_action_active()
            || v.animator.layers().get(LayerId::Action).weight > 0.0;
        (v.animator.is_aiming(), swinging)
    });
    let active = crate::horse_ride::weapon::upper_active(is_gun, aimed, just_fired, swinging);
    ride_upper_clip_for(crate::horse_ride::weapon::upper_action(kind, is_gun, active))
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
