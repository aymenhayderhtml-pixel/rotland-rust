use super::*;

impl FootIkState {
    /// Moves the hips and solves both legs in `local`. Runs after all clip layers and leans.
    pub fn apply(
        &mut self,
        joints: &FootJoints,
        parents: &[Option<usize>],
        order: &[usize],
        local: &mut [LocalTransform],
        globals: &mut [Mat4],
    ) {
        if !self.config.enabled || !self.has_ground {
            return;
        }
        let n = local.len().min(globals.len()).min(parents.len());
        if joints.hips >= n {
            return;
        }

        let dt = self.pending_dt;
        self.pending_dt = 0.0;
        forward_kinematics(parents, order, local, globals);

        let mut orig_ankles = [Vec3::ZERO; 2];
        let mut target_offsets = [0.0f32; 2];
        let mut target_normals = [Vec3::Y; 2];
        let mut target_hit_w = [0.0f32; 2];
        let mut target_hip_drop = 0.0f32;
        let max_tilt_rad = self.config.max_foot_tilt_deg.to_radians();

        for side in [0usize, 1] {
            let Some(leg) = joints.leg(side) else { continue };
            if leg.thigh >= n || leg.shin >= n || leg.foot >= n {
                continue;
            }
            let ankle = globals[leg.foot].w_axis.truncate();
            orig_ankles[side] = ankle;
            if let Some(hit) = self.ground_model[side] {
                target_hit_w[side] = 1.0;
                let ground_y = hit.point.y;
                let is_swing = (ankle.y - self.config.foot_height) > self.config.swing_lift_threshold;
                let raw_target_y = (ankle.y + ground_y).max(ground_y + self.config.foot_height);
                let offset_y = (raw_target_y - ankle.y).min(self.config.max_foot_lift);
                target_offsets[side] = offset_y;
                if !is_swing {
                    target_normals[side] = clamp_normal_tilt(hit.normal, max_tilt_rad);
                    target_hip_drop = target_hip_drop.max((-offset_y).max(0.0));
                }
            }
        }
        target_hip_drop = target_hip_drop.clamp(0.0, self.config.max_hip_drop);

        if dt > 0.0 {
            let hip_alpha = exp_alpha(self.config.hip_rate, dt);
            let foot_alpha = exp_alpha(self.config.foot_rate, dt);
            self.hip_drop += (target_hip_drop - self.hip_drop) * hip_alpha;
            for (side, f) in self.feet.iter_mut().enumerate() {
                f.hit_weight += (target_hit_w[side] - f.hit_weight) * foot_alpha;
                f.offset_y += (target_offsets[side] - f.offset_y) * foot_alpha;
                f.normal = smooth_normal(f.normal, target_normals[side], foot_alpha);
            }
        }

        let mut modified = false;
        let applied_hip_drop = self.hip_drop * self.weight;
        if applied_hip_drop > POS_EPS {
            let model_drop = Vec3::new(0.0, -applied_hip_drop, 0.0);
            let local_drop = match parents[joints.hips] {
                Some(p) if p < n && globals[p].determinant().abs() > DET_EPS => {
                    globals[p].inverse().transform_vector3(model_drop)
                }
                _ => model_drop,
            };
            local[joints.hips].0 += local_drop;
            forward_kinematics(parents, order, local, globals);
            modified = true;
        }

        if self.weight > WEIGHT_EPS {
            for side in [0usize, 1] {
                let Some(leg) = joints.leg(side) else { continue };
                if leg.thigh >= n || leg.shin >= n || leg.foot >= n {
                    continue;
                }
                let leg_w = (self.weight * self.feet[side].hit_weight).clamp(0.0, 1.0);
                if leg_w <= WEIGHT_EPS {
                    continue;
                }
                let target = LegTarget { orig_ankle: orig_ankles[side], foot: self.feet[side], leg_w };
                if solve_leg(leg, parents, local, globals, target) {
                    modified = true;
                }
            }
        }

        if modified {
            forward_kinematics(parents, order, local, globals);
        }
        self.update_probe_points(joints, globals, n);
    }
}
