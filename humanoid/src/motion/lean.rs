use super::*;

impl MotionState {
    /// Adds the procedural turn and acceleration lean on hips, spine and chest.
    pub fn apply_lean(&self, joints: &MotionJoints, local: &mut [LocalTransform]) {
        if !self.has_input {
            return;
        }
        let roll_rad = self.lean_roll_deg.to_radians();
        let pitch_rad = self.lean_pitch_deg.to_radians();
        if roll_rad.abs() <= LEAN_EPSILON_RAD && pitch_rad.abs() <= LEAN_EPSILON_RAD {
            return;
        }
        let shares = [
            (joints.hips, HIPS_LEAN_SHARE),
            (joints.spine, SPINE_LEAN_SHARE),
            (joints.chest, CHEST_LEAN_SHARE),
        ];
        for (joint, share) in shares {
            if let Some(idx) = joint
                && idx < local.len()
            {
                let dq = Quat::from_rotation_z(roll_rad * share)
                    * Quat::from_rotation_x(-pitch_rad * share);
                local[idx].1 = (dq * local[idx].1.normalize()).normalize();
            }
        }
    }
}
