//! Guard-post positioning during camp attacks (R58).

use glam::Vec3;

use super::config::CompanionConfig;
use super::geometry::{
    apply_step, camp_slot_offset, clamp_guard_step, steer_xz_dir, xz, yaw_from_xz,
};
use super::squad::MemberBody;
use super::tuning::STOP_RADIUS;
use super::types::CompanionAnim;

/// Moves a Guard-order teammate to their slot around `anchor` (camp gate) or idles there.
#[allow(clippy::too_many_arguments)]
pub(super) fn hold_guard_post(
    member: &mut MemberBody,
    anchor: Vec3,
    slot: usize,
    camp: Vec3,
    cfg: &CompanionConfig,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
) {
    let post = xz(anchor) + camp_slot_offset(slot);
    let post_3 = Vec3::new(post.x, anchor.y, post.y);
    let to_post = post - xz(member.position);
    let dist = to_post.length();
    if dist > STOP_RADIUS {
        let dir = steer_xz_dir(member, post_3, dt, nav, physics);
        let step = clamp_guard_step(member, dir * (cfg.walk_speed * dt).min(dist), camp, cfg);
        apply_step(member, step, move_body);
        member.yaw = yaw_from_xz(dir, member.yaw);
        member.anim = CompanionAnim::Walk;
    } else {
        member.nav_path.reset();
        member.anim = CompanionAnim::Idle;
    }
}
