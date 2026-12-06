use super::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct SmoothedFoot {
    pub(super) offset_y: f32,
    pub(super) normal: Vec3,
    pub(super) hit_weight: f32,
}

impl Default for SmoothedFoot {
    fn default() -> Self {
        Self { offset_y: 0.0, normal: Vec3::Y, hit_weight: 0.0 }
    }
}

pub(super) struct LegTarget {
    pub(super) orig_ankle: Vec3,
    pub(super) foot: SmoothedFoot,
    pub(super) leg_w: f32,
}

pub(super) fn exp_alpha(rate: f32, dt: f32) -> f32 {
    if !rate.is_finite() || rate <= 0.0 || dt <= 0.0 {
        return 0.0;
    }
    (1.0 - (-rate * dt).exp()).clamp(0.0, 1.0)
}

pub(super) fn normalize_or_up(v: Vec3) -> Vec3 {
    if v.is_finite() && v.length_squared() > NORMAL_EPS_SQ {
        v.normalize()
    } else {
        Vec3::Y
    }
}

pub(super) fn clamp_normal_tilt(normal: Vec3, max_tilt_rad: f32) -> Vec3 {
    let n = normalize_or_up(normal);
    if n.y <= 0.0 {
        return Vec3::Y;
    }
    let angle = n.y.clamp(-1.0, 1.0).acos();
    if angle <= max_tilt_rad || angle <= NORMAL_EPS {
        return n;
    }
    let axis = Vec3::Y.cross(n);
    if axis.length_squared() <= NORMAL_EPS_SQ {
        return Vec3::Y;
    }
    (Quat::from_axis_angle(axis.normalize(), max_tilt_rad) * Vec3::Y).normalize()
}

pub(super) fn smooth_normal(current: Vec3, target: Vec3, alpha: f32) -> Vec3 {
    let a = normalize_or_up(current);
    let b = normalize_or_up(target);
    let delta = Quat::from_rotation_arc(a, b);
    let step = Quat::IDENTITY.slerp(delta, alpha);
    normalize_or_up(step * a)
}
