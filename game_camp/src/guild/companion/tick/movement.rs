//! Per-member movement: follow teleport, order-driven movement and guard/stay posts.

use glam::{Vec2, Vec3};

use super::super::geometry::*;
use super::super::guard_post::hold_guard_post;
use super::super::order_hold;
use super::super::squad::MemberBody;
use super::super::tuning::*;
use super::super::types::CompanionAnim;
use super::TickShared;
use crate::guild::recruits::RecruitOrder;

/// Follow teleport: if far beyond teleportDistance and outside the player's view, snap near the player.
pub(super) fn follow_teleport(
    member: &mut MemberBody,
    slot: usize,
    my_follow_slot: usize,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    sh: &mut TickShared<'_, '_, '_>,
) -> bool {
    if member.order != RecruitOrder::Follow {
        return false;
    }
    let spot_xz = follow_spot(
        sh.world.player,
        sh.player_fwd_xz,
        sh.player_right_xz,
        my_follow_slot,
        sh.follower_count,
        sh.cfg,
    );
    let to_member = xz(member.position) - xz(sh.world.player);
    let dist = to_member.length();
    if dist > sh.cfg.teleport_distance && dist > EPSILON_SQ {
        let view_dot = (to_member / dist).dot(sh.player_fwd_xz);
        if view_dot <= TELEPORT_VIEW_DOT {
            let dest = Vec3::new(spot_xz.x, sh.world.player.y, spot_xz.y);
            let landed = move_body(dest, Vec3::ZERO);
            if landed.is_finite() {
                member.position = landed;
            }
            member.target_id = None;
            member.flee_target_id = None;
            member.anim = CompanionAnim::Idle;
            member.yaw = yaw_from_xz(sh.player_fwd_xz, member.yaw);
            sh.positions_scratch[slot].0 = member.position;
            return true;
        }
    }
    false
}

/// Non-combat movement by order.
#[allow(clippy::too_many_arguments)]
pub(super) fn order_movement(
    member: &mut MemberBody,
    slot: usize,
    my_follow_slot: usize,
    sep: Vec2,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
    sh: &TickShared<'_, '_, '_>,
) {
    match member.order {
        RecruitOrder::Follow => {
            move_follow(member, my_follow_slot, sep, dt, move_body, nav, physics, sh)
        }
        RecruitOrder::Hold => order_hold::hold_post(
            member,
            slot,
            sh.world.camp,
            sh.cfg,
            sep,
            dt,
            move_body,
            nav,
            physics,
        ),
        RecruitOrder::StayBack => order_hold::stay_back(
            member,
            sh.world.player,
            sh.player_fwd_xz,
            sh.cfg,
            sep,
            dt,
            move_body,
            nav,
            physics,
        ),
        RecruitOrder::Guard if sh.guard_anchor.is_some() => {
            let anchor = sh.guard_anchor.unwrap_or(sh.world.camp);
            hold_guard_post(
                member,
                anchor,
                slot,
                sh.world.camp,
                sh.cfg,
                dt,
                move_body,
                nav,
                physics,
            );
        }
        RecruitOrder::Guard => move_guard(member, slot, sep, dt, move_body, nav, physics, sh),
        RecruitOrder::Stay => move_stay(member, slot, dt, move_body, nav, physics, sh),
    }
}

#[allow(clippy::too_many_arguments)]
fn move_follow(
    member: &mut MemberBody,
    my_follow_slot: usize,
    sep: Vec2,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
    sh: &TickShared<'_, '_, '_>,
) {
    let world = sh.world;
    let cfg = sh.cfg;
    let spot = follow_spot(
        world.player,
        sh.player_fwd_xz,
        sh.player_right_xz,
        my_follow_slot,
        sh.follower_count,
        cfg,
    );
    let to_spot = spot - xz(member.position);
    let dist = to_spot.length();
    let dist_to_player = xz_dist(member.position, world.player);
    if dist > STOP_RADIUS {
        let running = dist > cfg.run_distance || dist_to_player > cfg.run_distance;
        let speed = if running { cfg.run_speed } else { cfg.walk_speed };
        let spot_3 = Vec3::new(spot.x, world.player.y, spot.y);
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
        member.yaw = yaw_from_xz(sh.player_fwd_xz, member.yaw);
        member.anim = CompanionAnim::Idle;
    }
}

#[allow(clippy::too_many_arguments)]
fn move_guard(
    member: &mut MemberBody,
    slot: usize,
    sep: Vec2,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
    sh: &TickShared<'_, '_, '_>,
) {
    let world = sh.world;
    let cfg = sh.cfg;
    let patrol_r = (cfg.guard_radius * GUARD_PATROL_RADIUS_RATIO).max(0.0);
    let dist_from_camp = xz_dist(member.position, world.camp);
    if dist_from_camp > cfg.guard_radius {
        let dir = steer_xz_dir(member, world.camp, dt, nav, physics);
        let step = clamp_guard_step(
            member,
            dir * (cfg.walk_speed * dt).min(dist_from_camp) + sep * (cfg.walk_speed * dt),
            world.camp,
            cfg,
        );
        apply_step(member, step, move_body);
        member.yaw = yaw_from_xz(dir, member.yaw);
        member.anim = CompanionAnim::Walk;
    } else if member.patrol_pause > 0.0 {
        member.nav_path.reset();
        member.patrol_pause = (member.patrol_pause - dt).max(0.0);
        member.anim = CompanionAnim::Idle;
    } else {
        let waypoint = xz(world.camp) + patrol_offset(slot, member.patrol_step, patrol_r);
        let to_wp = waypoint - xz(member.position);
        let dist = to_wp.length();
        if dist > STOP_RADIUS {
            let speed = cfg.walk_speed * GUARD_PATROL_SPEED_RATIO;
            let wp_3 = Vec3::new(waypoint.x, world.camp.y, waypoint.y);
            let dir = steer_xz_dir(member, wp_3, dt, nav, physics);
            let step = clamp_guard_step(
                member,
                dir * (speed * dt).min(dist) + sep * (speed * dt),
                world.camp,
                cfg,
            );
            apply_step(member, step, move_body);
            member.yaw = yaw_from_xz(dir, member.yaw);
            member.anim = CompanionAnim::Walk;
        } else {
            member.nav_path.reset();
            member.patrol_step = (member.patrol_step + 1) % PATROL_WAYPOINTS;
            member.patrol_pause = cfg.patrol_pause_seconds.max(0.0);
            member.anim = CompanionAnim::Idle;
        }
    }
}

fn move_stay(
    member: &mut MemberBody,
    slot: usize,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
    sh: &TickShared<'_, '_, '_>,
) {
    let world = sh.world;
    let cfg = sh.cfg;
    let home = xz(world.camp) + camp_slot_offset(slot);
    let to_home = home - xz(member.position);
    let dist = to_home.length();
    if dist > STOP_RADIUS {
        let home_3 = Vec3::new(home.x, world.camp.y, home.y);
        let dir = steer_xz_dir(member, home_3, dt, nav, physics);
        let step = dir * (cfg.walk_speed * dt).min(dist);
        apply_step(member, step, move_body);
        member.yaw = yaw_from_xz(dir, member.yaw);
        member.anim = CompanionAnim::Walk;
    } else {
        member.nav_path.reset();
        member.anim = CompanionAnim::Idle;
    }
}
