use super::*;

impl MotionState {
    /// Blends the directional and turn clips over the lower body in `local`.
    #[allow(clippy::too_many_arguments)] // one call site; the inputs are unrelated
    pub fn apply_legs(
        &self,
        rig: &Rig,
        clips: &MotionClips<'_>,
        time_loco: f32,
        run_fraction: f32,
        lower_mask: &[f32],
        local: &mut [LocalTransform],
        scratch: &mut [LocalTransform],
    ) {
        let params = LegSampleParams {
            time_loco,
            run_fraction,
            lower_mask,
        };
        self.apply_legs_sampled(clips.as_slots(), params, local, scratch, |clip, t, out| {
            rig.local_pose_into(clip, t, out);
        });
    }

    pub(crate) fn apply_legs_sampled<T, F>(
        &self,
        clips: ClipSlots<T>,
        params: LegSampleParams<'_>,
        local: &mut [LocalTransform],
        scratch: &mut [LocalTransform],
        mut sample: F,
    ) where
        T: Copy,
        F: FnMut(T, f32, &mut [LocalTransform]),
    {
        if !self.has_input
            || local.is_empty()
            || scratch.is_empty()
            || params.lower_mask.is_empty()
        {
            return;
        }
        let dir_amt = self.directional_amount();
        let turn_amt = self.turn_amount.abs();
        if dir_amt <= WEIGHT_EPSILON && turn_amt <= WEIGHT_EPSILON {
            return;
        }

        let rf = params.run_fraction.clamp(0.0, 1.0);
        let mut list = ClipBlendList::new();
        list.push_dir(clips.walk_back, clips.run_back, self.weights.back.max(0.0), rf);
        list.push_dir(clips.strafe_l, clips.run_strafe_l, self.weights.left.max(0.0), rf);
        list.push_dir(clips.strafe_r, clips.run_strafe_r, self.weights.right.max(0.0), rf);

        let present_sum = list.total_weight();
        if present_sum > WEIGHT_EPSILON {
            let mut w_acc = (1.0 - present_sum).max(0.0);
            for (clip, w) in list.iter() {
                w_acc += w;
                let alpha = (w / w_acc).clamp(0.0, 1.0);
                sample(clip, params.time_loco, scratch);
                blend_pose_masked(local, scratch, alpha, params.lower_mask);
            }
        }

        if turn_amt > WEIGHT_EPSILON {
            let turn_clip = if self.turn_amount > 0.0 {
                clips.turn_l
            } else {
                clips.turn_r
            };
            if let Some(clip) = turn_clip {
                sample(clip, params.time_loco, scratch);
                blend_pose_masked(local, scratch, turn_amt, params.lower_mask);
            }
        }
    }
}
