use glam::{Quat, Vec3};
use pack::{ChannelKind, Clip, Skeleton};

/// Bone names treated as lower-body when classifying a clip as full-body vs upper-body.
const LOWER_BONES: &[&str] = &[
    "root",
    "hips",
    "pelvis",
    "thigh_L",
    "shin_L",
    "foot_L",
    "toe_L",
    "upper_leg_L",
    "lower_leg_L",
    "thigh_R",
    "shin_R",
    "foot_R",
    "toe_R",
    "upper_leg_R",
    "lower_leg_R",
];

/// Parsed `--pose=<clip>[@<seconds>]` request.
#[derive(Clone, Debug, PartialEq)]
pub struct PoseSpec {
    pub clip: String,
    pub time: Option<f32>,
}

/// Which mask/layer strategy a `--pose` clip uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoseLayer {
    UpperAction,
    FullBody,
}

/// Parses `<clip>[@<seconds>]`. Rejects empty clip names and non-numeric timestamps.
pub(crate) fn parse_pose_flag(raw: &str) -> Option<PoseSpec> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    if let Some((clip, time_raw)) = trimmed.split_once('@') {
        let clip = clip.trim();
        let time_str = time_raw.trim();
        if clip.is_empty() || time_str.is_empty() {
            return None;
        }
        let secs: f32 = time_str.parse().ok()?;
        if !secs.is_finite() {
            return None;
        }
        Some(PoseSpec {
            clip: clip.to_string(),
            time: Some(secs.max(0.0)),
        })
    } else {
        Some(PoseSpec {
            clip: trimmed.to_string(),
            time: None,
        })
    }
}

/// Resolves the frozen timestamp for a clip (defaults to the midpoint `duration * 0.5`).
pub(crate) fn resolve_pose_time(requested: Option<f32>, duration: f32) -> f32 {
    let dur = if duration.is_finite() && duration > 0.0 {
        duration
    } else {
        0.0
    };
    match requested {
        Some(t) if t.is_finite() => t.clamp(0.0, dur),
        _ => dur * 0.5,
    }
}

/// Returns `true` when `clip` moves any lower-body bone away from rest pose.
/// Upper-body clips in `models.pack` key unmentioned lower bones once at rest pose.
pub(crate) fn is_full_body_clip(clip: &Clip, skeleton: Option<&Skeleton>) -> bool {
    let Some(skel) = skeleton else {
        return true;
    };
    for ch in &clip.channels {
        let Some(joint) = skel.joints.get(ch.joint as usize) else {
            continue;
        };
        if !LOWER_BONES.contains(&joint.name.as_str()) {
            continue;
        }
        match ch.kind {
            ChannelKind::Translation => {
                let rest = Vec3::from(joint.rest_translation);
                if ch
                    .values
                    .iter()
                    .any(|v| (Vec3::new(v[0], v[1], v[2]) - rest).length_squared() > 1e-6)
                {
                    return true;
                }
            }
            ChannelKind::Rotation => {
                let rest = Quat::from_array(joint.rest_rotation).normalize();
                if ch
                    .values
                    .iter()
                    .any(|v| Quat::from_array(*v).normalize().dot(rest).abs() < 1.0 - 1e-4)
                {
                    return true;
                }
            }
            ChannelKind::Scale => {
                let rest = Vec3::from(joint.rest_scale);
                if ch
                    .values
                    .iter()
                    .any(|v| (Vec3::new(v[0], v[1], v[2]) - rest).length_squared() > 1e-6)
                {
                    return true;
                }
            }
        }
    }
    false
}
