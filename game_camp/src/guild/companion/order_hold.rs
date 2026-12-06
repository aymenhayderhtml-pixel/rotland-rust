//! R59: per-frame movement for the Hold ("stand here") and Stay back ("follow far behind") orders.

use glam::{Vec2, Vec3};

use super::config::CompanionConfig;
use super::geometry::{
    apply_step, camp_slot_offset, steer_xz_dir, xz, xz_dist, yaw_from_xz,
};
use super::squad::MemberBody;
use super::tuning::{EPSILON_SQ, STOP_RADIUS};
use super::types::CompanionAnim;
use crate::guild::recruits::RecruitOrder;

/// Orders that keep their feet still in a fight (they face the zombie but do not chase it).
pub(super) fn holds_ground(order: RecruitOrder) -> bool {
    matches!(order, RecruitOrder::Stay | RecruitOrder::Hold)
}

/// Hold: walk to the hold point (or the camp slot when none is set) and stand there.
#[allow(clippy::too_many_arguments)]
pub(super) fn hold_post(
    member: &mut MemberBody,
    slot: usize,
    camp: Vec3,
    cfg: &CompanionConfig,
    sep: Vec2,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
) {
    let post_3 = member.hold_point.unwrap_or_else(|| {
        let o = camp_slot_offset(slot);
        Vec3::new(camp.x + o.x, camp.y, camp.z + o.y)
    });
    let to_post = xz(post_3) - xz(member.position);
    let dist = to_post.length();
    if dist > STOP_RADIUS {
        let dir = steer_xz_dir(member, post_3, dt, nav, physics);
        let step = dir * (cfg.walk_speed * dt).min(dist) + sep * (cfg.walk_speed * dt);
        apply_step(member, step, move_body);
        member.yaw = yaw_from_xz(dir, member.yaw);
        member.anim = CompanionAnim::Walk;
    } else if sep.length_squared() > EPSILON_SQ {
        apply_step(member, sep * (cfg.walk_speed * dt), move_body);
        member.anim = CompanionAnim::Walk;
    } else {
        member.nav_path.reset();
        member.anim = CompanionAnim::Idle;
    }
}

/// Stay back: keep `stayBackDistance` behind the player (sideways spread comes from separation).
#[allow(clippy::too_many_arguments)]
pub(super) fn stay_back(
    member: &mut MemberBody,
    player: Vec3,
    player_fwd_xz: Vec2,
    cfg: &CompanionConfig,
    sep: Vec2,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
) {
    let spot = xz(player) - player_fwd_xz * cfg.stay_back_distance;
    let spot_3 = Vec3::new(spot.x, player.y, spot.y);
    let to_spot = spot - xz(member.position);
    let dist = to_spot.length();
    if dist > STOP_RADIUS {
        let dist_to_player = xz_dist(member.position, player);
        let running = dist > cfg.run_distance || dist_to_player > cfg.run_distance;
        let speed = if running { cfg.run_speed } else { cfg.walk_speed };
        let dir = steer_xz_dir(member, spot_3, dt, nav, physics);
        let step = dir * (speed * dt).min(dist) + sep * (cfg.walk_speed * dt);
        apply_step(member, step, move_body);
        member.yaw = yaw_from_xz(dir, member.yaw);
        member.anim = if running {
            CompanionAnim::Run
        } else {
            CompanionAnim::Walk
        };
    } else if sep.length_squared() > EPSILON_SQ {
        apply_step(member, sep * (cfg.walk_speed * dt), move_body);
        member.anim = CompanionAnim::Walk;
    } else {
        member.nav_path.reset();
        member.yaw = yaw_from_xz(player_fwd_xz, member.yaw);
        member.anim = CompanionAnim::Idle;
    }
}
