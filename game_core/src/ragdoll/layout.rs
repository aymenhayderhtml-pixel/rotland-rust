//! Body layout: turns the rig's bone positions into capsule segments (R86). Pure maths.

use glam::{Quat, Vec3};

use super::config::RagdollConfig;

/// One capsule in its spawn pose, in model space (the zombie's feet at the origin).
#[derive(Clone, Debug, PartialEq)]
pub struct SegmentPlan {
    pub name: String,
    pub center: Vec3,
    pub rot: Quat,
    /// Half of the cylinder length (the capsule's end caps add `radius` on each side).
    pub half_len: f32,
    pub radius: f32,
    pub mass: f32,
    /// Index of the parent segment in the plan (None for the root).
    pub parent: Option<usize>,
    /// Joint point on the parent, in the parent's frame.
    pub parent_anchor: Vec3,
    /// Joint point on this segment, in its own frame.
    pub child_anchor: Vec3,
    /// Swing limit in radians.
    pub limit_rad: f32,
    /// Rig bone where the segment starts (the bone it drives).
    pub from_bone: String,
}

/// Builds the segment plan. `bone` gives a rig bone's model-space position by name; None if the
/// rig lacks that bone (the layout then fails, so the zombie keeps the cheap death).
pub fn plan_segments(cfg: &RagdollConfig, bone: &dyn Fn(&str) -> Option<Vec3>) -> Option<Vec<SegmentPlan>> {
    plan_segments_omitting(cfg, bone, &|_| false)
}

/// Like `plan_segments`, but a segment whose start bone is `omit` (a lost limb, R87) is left out,
/// and so is every segment hanging off an omitted one. The rest of the body is planned as usual.
pub fn plan_segments_omitting(
    cfg: &RagdollConfig,
    bone: &dyn Fn(&str) -> Option<Vec3>,
    omit: &dyn Fn(&str) -> bool,
) -> Option<Vec<SegmentPlan>> {
    let mut plan: Vec<SegmentPlan> = Vec::with_capacity(cfg.segments.len());
    let mut omitted: Vec<&str> = Vec::new();
    for def in &cfg.segments {
        if omit(&def.from) {
            omitted.push(&def.name);
            continue;
        }
        let from = bone(&def.from)?;
        let parent = match &def.parent {
            Some(p) if omitted.contains(&p.as_str()) => {
                omitted.push(&def.name);
                continue;
            }
            Some(p) => Some(plan.iter().position(|q| &q.name == p)?),
            None => None,
        };
        let (dir, length) = match &def.to {
            Some(to_bone) => {
                let to = bone(to_bone)?;
                let d = to - from;
                (d.normalize_or_zero(), d.length())
            }
            None => (leaf_direction(parent.map(|i| &plan[i]), from), def.length),
        };
        let dir = if dir.length_squared() < 1e-8 { Vec3::Y } else { dir };
        let length = length.max(2.0 * def.radius + 0.02);
        let rot = Quat::from_rotation_arc(Vec3::Y, dir);
        // The segment starts at `from`, so its joint sits `length / 2` below the centre.
        let center = from + dir * (length * 0.5);
        let half_len = (length * 0.5 - def.radius).max(0.01);
        let (parent_anchor, child_anchor) = match parent {
            Some(i) => {
                let p = &plan[i];
                (p.rot.inverse() * (from - p.center), Vec3::new(0.0, -length * 0.5, 0.0))
            }
            None => (Vec3::ZERO, Vec3::ZERO),
        };
        plan.push(SegmentPlan {
            name: def.name.clone(),
            center,
            rot,
            half_len,
            radius: def.radius,
            mass: def.mass,
            parent,
            parent_anchor,
            child_anchor,
            limit_rad: def.limit_deg.to_radians(),
            from_bone: def.from.clone(),
        });
    }
    Some(plan)
}

/// Direction of a leaf: continue from the parent's start toward this segment's start.
fn leaf_direction(parent: Option<&SegmentPlan>, from: Vec3) -> Vec3 {
    match parent {
        Some(p) => {
            let parent_start = p.center - p.rot * Vec3::Y * (p.half_len + p.radius);
            (from - parent_start).normalize_or_zero()
        }
        None => Vec3::Y,
    }
}
