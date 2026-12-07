use humanoid::{FullBodyOptions, HumanoidAnimator, LayerId, Locomotion, MaskId};
use pack::{Clip, ModelPack, Skeleton};

use crate::play::{HandChange, PlayState};
use crate::player_visual::PlayerVisual;

use super::pose::{PoseLayer, PoseSpec, is_full_body_clip, resolve_pose_time};
use super::state::AnimShotState;

/// Looks up the `HandChange` to equip `--weapon=<id>` (`none`/`unarmed` clears the hand).
pub fn weapon_hand_change(play: &PlayState, weapon_id: &str) -> Option<HandChange> {
    if weapon_id.eq_ignore_ascii_case("none") || weapon_id.eq_ignore_ascii_case("unarmed") {
        return Some(HandChange::Weapon(None));
    }
    if let Some(def) = play.weapons.get(weapon_id).cloned() {
        return Some(HandChange::Weapon(Some(def)));
    }
    if play.items.get(weapon_id).is_some_and(|d| d.holdable) {
        return Some(HandChange::Tool(weapon_id.to_string()));
    }
    None
}

/// Applies `spec` to `animator` on the upper-body or full-body layer and advances to the frozen timestamp.
pub fn apply_pose(
    animator: &mut HumanoidAnimator,
    clip: &Clip,
    skeleton: Option<&Skeleton>,
    spec: &PoseSpec,
) -> Option<(PoseLayer, f32)> {
    let t = resolve_pose_time(spec.time, clip.duration);
    let layer = if is_full_body_clip(clip, skeleton) {
        PoseLayer::FullBody
    } else {
        PoseLayer::UpperAction
    };
    let opts = FullBodyOptions {
        speed: 1.0,
        looping: false,
        hold_last: true,
        fade_in: 0.0,
        fade_out: 0.0,
    };
    if !animator.play_full_body(&clip.name, opts) {
        return None;
    }
    let mask = match layer {
        PoseLayer::UpperAction => MaskId::Upper,
        PoseLayer::FullBody => MaskId::Full,
    };
    animator.layers_mut().get_mut(LayerId::FullBody).mask = mask;
    animator.update(t, Locomotion::default());
    Some((layer, t))
}

/// Applies `--pose` once after the player visual and weapon model have been set up.
pub fn apply_pending_pose(shot: &mut AnimShotState, pv: &mut PlayerVisual, pack: &ModelPack) {
    if shot.pose_applied {
        return;
    }
    shot.pose_applied = true;
    let Some(spec) = shot.pose.as_ref() else {
        return;
    };
    let Some(model) = pack.find("human_player") else {
        log::warn!("--pose: human_player model missing from pack");
        return;
    };
    let Some(clip) = model.clips.iter().find(|c| c.name == spec.clip) else {
        log::warn!("--pose: unknown clip '{}'", spec.clip);
        return;
    };
    if let Some((layer, t)) = apply_pose(&mut pv.animator, clip, model.skeleton.as_ref(), spec) {
        shot.pose_frozen = true;
        log::info!("--pose: applied '{}' ({layer:?}) frozen at {t:.3}s", spec.clip);
    } else {
        log::warn!("--pose: animator could not play '{}'", spec.clip);
    }
}
