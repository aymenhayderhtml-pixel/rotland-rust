use super::*;

pub(super) fn solve_leg(
    leg: LegJoints,
    parents: &[Option<usize>],
    local: &mut [LocalTransform],
    globals: &[Mat4],
    target: LegTarget,
) -> bool {
    let hip_pos = globals[leg.thigh].w_axis.truncate();
    let knee_pos = globals[leg.shin].w_axis.truncate();
    let cur_ankle = globals[leg.foot].w_axis.truncate();
    let old_v1 = knee_pos - hip_pos;
    let old_v2 = cur_ankle - knee_pos;
    let l1 = old_v1.length();
    let l2 = old_v2.length();
    if l1 < MIN_BONE_LEN || l2 < MIN_BONE_LEN {
        return false;
    }

    let full_target = Vec3::new(
        target.orig_ankle.x,
        target.orig_ankle.y + target.foot.offset_y,
        target.orig_ankle.z,
    );
    let target_pos = cur_ankle.lerp(full_target, target.leg_w);
    let move_leg = (target_pos - cur_ankle).length_squared() > POS_EPS_SQ;

    let full_tilt = Quat::from_rotation_arc(Vec3::Y, normalize_or_up(target.foot.normal));
    let tilt_quat = Quat::IDENTITY.slerp(full_tilt, target.leg_w).normalize();
    let tilt_foot = tilt_quat.w.abs() < 1.0 - QUAT_EPS;
    if !move_leg && !tilt_foot {
        return false;
    }

    let r_shin_old = matrix_rotation(globals[leg.shin]);
    let r_foot_old = matrix_rotation(globals[leg.foot]);
    let r_shin_new = if move_leg {
        let new_knee = solve_two_bone_ik(hip_pos, target_pos, l1, l2, KNEE_POLE_DIR);
        let r_thigh_old = matrix_rotation(globals[leg.thigh]);
        let r_parent = match parents.get(leg.thigh).copied().flatten() {
            Some(p) if p < globals.len() => matrix_rotation(globals[p]),
            _ => Quat::IDENTITY,
        };
        let new_v1 = new_knee - hip_pos;
        let dq1 = if new_v1.length_squared() > DIR_EPS_SQ {
            Quat::from_rotation_arc(old_v1 / l1, new_v1.normalize())
        } else {
            Quat::IDENTITY
        };
        let r_thigh_new = (dq1 * r_thigh_old).normalize();
        local[leg.thigh].1 = (r_parent.inverse() * r_thigh_new).normalize();

        let mid_v2 = (dq1 * (old_v2 / l2)).normalize();
        let new_v2 = target_pos - new_knee;
        let dq2 = if new_v2.length_squared() > DIR_EPS_SQ {
            Quat::from_rotation_arc(mid_v2, new_v2.normalize())
        } else {
            Quat::IDENTITY
        };
        let r_shin = (dq2 * (dq1 * r_shin_old).normalize()).normalize();
        local[leg.shin].1 = (r_thigh_new.inverse() * r_shin).normalize();
        r_shin
    } else {
        r_shin_old
    };

    let r_foot_new = (tilt_quat * r_foot_old).normalize();
    local[leg.foot].1 = (r_shin_new.inverse() * r_foot_new).normalize();
    true
}

pub(super) fn find_any(names: &[&str], candidates: &[&str]) -> Option<usize> {
    candidates.iter().find_map(|c| names.iter().position(|n| n == c))
}

pub(super) fn hit_to_model(hit: GroundHit, inv_char_world: Mat4) -> Option<GroundHit> {
    if !hit.point.is_finite() {
        return None;
    }
    let point = inv_char_world.transform_point3(hit.point);
    let normal = if hit.normal.is_finite() {
        normalize_or_up(inv_char_world.transform_vector3(hit.normal))
    } else {
        Vec3::Y
    };
    Some(GroundHit { point, normal })
}

pub(super) fn matrix_rotation(m: Mat4) -> Quat {
    if m.is_finite() && m.determinant().abs() > DET_EPS {
        m.to_scale_rotation_translation().1.normalize()
    } else {
        Quat::IDENTITY
    }
}
