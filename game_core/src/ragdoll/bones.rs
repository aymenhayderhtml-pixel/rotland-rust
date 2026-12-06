//! Maps rig joints onto ragdoll segments and back (R86). Pure maths.
//!
//! Each joint follows the segment whose `from` bone is the joint itself or its nearest ancestor.
//! At spawn we store the joint's offset from that segment; every frame the joint's world matrix is
//! the segment's body matrix times that offset, so the skin moves rigidly with the body.

use glam::Mat4;

use super::layout::SegmentPlan;

/// For each joint (in rig order), the index of the segment that drives it, or None.
pub fn joint_anchors(names: &[String], parents: &[Option<usize>], plan: &[SegmentPlan]) -> Vec<Option<usize>> {
    let own: Vec<Option<usize>> = names
        .iter()
        .map(|n| plan.iter().position(|s| &s.from_bone == n))
        .collect();
    (0..names.len()).map(|j| anchor_of(j, parents, &own, 0)).collect()
}

fn anchor_of(j: usize, parents: &[Option<usize>], own: &[Option<usize>], depth: usize) -> Option<usize> {
    // The depth guard stops a malformed (looping) parent list from recursing forever.
    if depth > parents.len() {
        return None;
    }
    if let Some(s) = own[j] {
        return Some(s);
    }
    parents[j].and_then(|p| anchor_of(p, parents, own, depth + 1))
}

/// Offsets of every joint from its anchor segment, given the segments' spawn matrices and the
/// joints' spawn globals (all in model space). Unanchored joints keep their spawn global.
pub fn joint_offsets(seg_world: &[Mat4], anchors: &[Option<usize>], globals: &[Mat4]) -> Vec<Mat4> {
    anchors
        .iter()
        .zip(globals)
        .map(|(a, g)| match a {
            Some(s) => seg_world[*s].inverse() * *g,
            None => *g,
        })
        .collect()
}

/// Joint globals for the current segment matrices. Unanchored joints use their stored offset as is.
pub fn joint_globals(seg_world: &[Mat4], anchors: &[Option<usize>], offsets: &[Mat4]) -> Vec<Mat4> {
    anchors
        .iter()
        .zip(offsets)
        .map(|(a, o)| match a {
            Some(s) => seg_world[*s] * *o,
            None => *o,
        })
        .collect()
}
