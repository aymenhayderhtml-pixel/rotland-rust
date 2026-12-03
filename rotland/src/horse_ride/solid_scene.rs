//! The test scene of `--horse=solid` (R52-10): a fence across the horse's path and a pine tree to its
//! right, both ahead of it, so a ridden horse trotting on must stop at the fence.

use glam::Vec3;

/// Metres ahead of the horse to the fence line (new: DECISIONS 2026-12-03, the solid picture).
const FENCE_AHEAD_M: f32 = 7.0;
/// Metres ahead of the horse to the tree (new: DECISIONS 2026-12-03, the solid picture).
const TREE_AHEAD_M: f32 = 12.0;
/// Metres to the horse's right of the tree (new: DECISIONS 2026-12-03, the solid picture).
const TREE_RIGHT_M: f32 = 2.0;
/// Width of the fence line: two fence sections side by side (new: DECISIONS 2026-12-03).
const FENCE_SECTION_M: f32 = 2.0;

/// The props of the solid scene as (pack model, position, yaw). The fence is two `fence_wood_section`s
/// across the path and the tree is `tree_pine_01`. `ground` gives the height at (x, z).
pub fn solid_scenery(horse: Vec3, yaw: f32, ground: &dyn Fn(f32, f32) -> f32) -> Vec<(&'static str, Vec3, f32)> {
    let forward = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
    let right = Vec3::new(-forward.z, 0.0, forward.x);
    let at = |p: Vec3| Vec3::new(p.x, ground(p.x, p.z), p.z);
    let fence = horse + forward * FENCE_AHEAD_M;
    let tree = horse + forward * TREE_AHEAD_M + right * TREE_RIGHT_M;
    vec![
        ("fence_wood_section", at(fence - right * (FENCE_SECTION_M * 0.5)), yaw),
        ("fence_wood_section", at(fence + right * (FENCE_SECTION_M * 0.5)), yaw),
        ("tree_pine_01", at(tree), 0.0),
    ]
}
