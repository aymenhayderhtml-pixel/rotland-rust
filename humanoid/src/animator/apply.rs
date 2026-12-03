//! Animator part: the apply functions of `HumanoidAnimator`.

use super::HumanoidAnimator;
use engine::anim::Rig;
use glam::Mat4;
use crate::layers::{LayerBlend, LayerId};
use crate::mask::MaskId;
use crate::pose_buffer::{add_pose_masked, blend_pose_masked};
use super::{LAYER_EPSILON, SWING_MAX_TIME, DEFAULT_OFF_HAND_GRIP};

impl HumanoidAnimator {
    /// Writes character skin matrices into `out`.
    pub fn write_skin(&mut self, rig: &Rig, out: &mut [Mat4]) {
        if self.dirty {
            self.recompute_skin(rig);
            self.dirty = false;
        }
        let n = self.cached_skin.len().min(out.len());
        out[..n].copy_from_slice(&self.cached_skin[..n]);
    }

    pub(super) fn apply_layer(&mut self, rig: &Rig, id: LayerId) {
        let layer = self.layers.get(id);
        if layer.weight <= LAYER_EPSILON {
            return;
        }
        let Some(clip_name) = layer.clip.as_deref() else { return };
        let Some(clip) = self.clips.get(clip_name) else { return };
        let (weight, time, blend) = (layer.weight, layer.time, layer.blend);
        let mask = self.masks.weights(layer.mask);
        let (base, scratch) = self.pool.pair_mut(0, 1);
        rig.local_pose_into(clip, time, scratch);
        match blend {
            LayerBlend::Override => blend_pose_masked(base, scratch, weight, mask),
            LayerBlend::Additive => add_pose_masked(base, scratch, rig.rest_pose(), weight, mask),
        }
    }

    pub(super) fn apply_action_stage(&mut self, rig: &Rig) {
        let Some(act) = &self.action else {
            if self.action_anim.is_upper_active() {
                self.apply_layer(rig, LayerId::Action);
            }
            return;
        };
        let w = act.weight();
        if act.clip_name == "melee_2h" {
            let t = (act.time * act.speed).clamp(0.0, SWING_MAX_TIME);
            let swing_w = if act.time < act.fade_in { 1.0 } else { w };
            if swing_w > LAYER_EPSILON {
                crate::swing::apply_two_hand_swing_pose(rig, self.pool.get_mut(0), t, swing_w);
            }
        } else if w > LAYER_EPSILON
            && let Some(ac) = self.clips.get(&act.clip_name)
        {
            let mask = self.masks.weights(self.layers.get(LayerId::Action).mask);
            let (base, scratch) = self.pool.pair_mut(0, 1);
            rig.local_pose_into(ac, act.time * act.speed, scratch);
            blend_pose_masked(base, scratch, w, mask);
        }
    }

    pub(super) fn apply_ik_stage(&mut self, rig: &Rig) {
        let is_swinging = self.action.as_ref().is_some_and(|a| a.clip_name == "melee_2h");
        let is_two_handed_active = self.two_handed
            || self.stance.off_hand_grip().is_some()
            || (self.weapon_name.is_none() && is_swinging);
        if is_two_handed_active && is_swinging {
            let grip_offset = self
                .off_hand_grip
                .or_else(|| self.stance.off_hand_grip())
                .unwrap_or(DEFAULT_OFF_HAND_GRIP);
            let (hold_pos, hold_rot) = if let Some(hold) = self.weapon_hold() {
                (hold.pos, hold.rot_deg)
            } else {
                let wname = self.weapon_name.as_deref().unwrap_or("bat");
                crate::weapon::weapon_hold_for(wname)
            };
            crate::ik::apply_two_hand_left_grip_ik(
                &self.parents,
                &self.order,
                self.pool.get_mut(0),
                rig,
                hold_pos,
                hold_rot,
                grip_offset,
            );
            return;
        }

        let ik_weight = if self.aim.is_reloading() {
            0.0 // new: DECISIONS 2026-11-23
        } else {
            self.stance.left_ik_weight()
        };
        if ik_weight > LAYER_EPSILON
            && let Some(grip_offset) = self.stance.off_hand_grip()
        {
            let hold = self.stance.hold();
            if ik_weight >= 1.0 - LAYER_EPSILON {
                // new: DECISIONS 2026-11-23
                crate::ik::apply_two_hand_left_grip_ik(
                    &self.parents,
                    &self.order,
                    self.pool.get_mut(0),
                    rig,
                    hold.pos,
                    hold.rot_deg,
                    grip_offset,
                );
            } else {
                let mask = self.masks.weights(MaskId::LeftArm);
                let (base, scratch) = self.pool.pair_mut(0, 1);
                scratch.copy_from_slice(base);
                crate::ik::apply_two_hand_left_grip_ik(
                    &self.parents,
                    &self.order,
                    scratch,
                    rig,
                    hold.pos,
                    hold.rot_deg,
                    grip_offset,
                );
                blend_pose_masked(base, scratch, ik_weight, mask);
            }
            return;
        }

        let aim_amount = self.layers.get(LayerId::Aim).weight;
        if self.two_handed
            && !self.aim.is_reloading()
            && self.stance.off_hand_grip().is_none()
            && aim_amount > LAYER_EPSILON
        {
            let grip_offset = self.off_hand_grip.unwrap_or(DEFAULT_OFF_HAND_GRIP);
            let wname = self.weapon_name.as_deref().unwrap_or("bat");
            let (hold_pos, hold_rot) = crate::weapon::weapon_hold_for(wname);
            crate::ik::apply_two_hand_left_grip_ik(
                &self.parents,
                &self.order,
                self.pool.get_mut(0),
                rig,
                hold_pos,
                hold_rot,
                grip_offset,
            );
        }
    }

    pub(super) fn apply_full_body_stage(&mut self, rig: &Rig) {
        let Some(fb) = &self.full_body else { return };
        let weight = fb.weight();
        if weight <= LAYER_EPSILON {
            return;
        }
        let Some(curr_clip) = self.clips.get(fb.clip_name()) else { return };
        let mask = self.masks.weights(self.layers.get(LayerId::FullBody).mask);
        let curr_t = fb.sample_time();
        if let Some(prev) = fb.prev()
            && let Some(prev_clip) = self.clips.get(prev.clip_name())
        {
            let (alpha, prev_t) = (prev.alpha(), prev.sample_time());
            let (base, curr_buf, prev_buf) = self.pool.triple_mut();
            rig.local_pose_into(curr_clip, curr_t, curr_buf);
            rig.local_pose_into(prev_clip, prev_t, prev_buf);
            blend_pose_masked(prev_buf, curr_buf, alpha, mask);
            blend_pose_masked(base, prev_buf, weight, mask);
        } else {
            let (base, fb_buf) = self.pool.pair_mut(0, 1);
            rig.local_pose_into(curr_clip, curr_t, fb_buf);
            blend_pose_masked(base, fb_buf, weight, mask);
        }
    }
}
