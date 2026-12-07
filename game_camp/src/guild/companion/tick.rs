//! Per-frame companion update: targeting, follow, guard, stay, combat, and regeneration.

use glam::Vec2;
use glam::Vec3;

use super::ai_config::CompanionAiConfig;
use super::config::CompanionConfig;
use super::geometry::normalize_xz_or;
use super::lines::CompanionLinesConfig;
use super::squad::{CompanionSquad, MemberBody};
use super::types::{CompanionContext, CompanionEvent, CompanionWorld};
use crate::guild::recruits::RecruitOrder;

mod movement;
mod phases;

use movement::{follow_teleport, order_movement};
use phases::{combat_phase, refresh_targets, regen, scavenger_phase, smart_phase};

/// Disjoint borrows shared by every per-member phase of one tick.
pub(super) struct TickShared<'a, 'w, 'c> {
    pub(super) world: &'a CompanionWorld<'w>,
    pub(super) ctx: &'a CompanionContext<'c>,
    pub(super) cfg: &'a CompanionConfig,
    pub(super) ai_cfg: &'a CompanionAiConfig,
    pub(super) lines_cfg: &'a CompanionLinesConfig,
    pub(super) global_speech_cd: &'a mut f32,
    pub(super) positions_scratch: &'a mut Vec<(Vec3, bool)>,
    pub(super) guard_anchor: Option<Vec3>,
    pub(super) player_fwd_xz: Vec2,
    pub(super) player_right_xz: Vec2,
    pub(super) follower_count: usize,
}

impl CompanionSquad {
    /// Advances all teammates by `dt` seconds using `move_body(from, wanted_step)` for ground/wall collision.
    pub fn tick(
        &mut self,
        world: &CompanionWorld<'_>,
        move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
        dt: f32,
        events: &mut Vec<CompanionEvent>,
    ) {
        self.tick_with_nav(world, move_body, dt, events, None, None);
    }

    /// Advances all teammates with optional navmesh pathfinding (`nav` + `physics` line-of-sight).
    pub fn tick_with_nav(
        &mut self,
        world: &CompanionWorld<'_>,
        move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
        dt: f32,
        events: &mut Vec<CompanionEvent>,
        nav: Option<&dyn game_core::nav::NavQuery>,
        physics: Option<&physics::PhysicsWorld>,
    ) {
        let ctx = CompanionContext::default();
        self.tick_smart(world, &ctx, move_body, dt, events, nav, physics);
    }

    /// Advances all teammates with S7 smart tactical AI (utility + `bonsai-bt`) and S8 context lines.
    #[allow(clippy::too_many_arguments)]
    pub fn tick_smart(
        &mut self,
        world: &CompanionWorld<'_>,
        ctx: &CompanionContext<'_>,
        move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
        dt: f32,
        events: &mut Vec<CompanionEvent>,
        nav: Option<&dyn game_core::nav::NavQuery>,
        physics: Option<&physics::PhysicsWorld>,
    ) {
        let dt = if dt.is_finite() && dt > 0.0 { dt } else { 0.0 };
        if self.members.is_empty() {
            return;
        }
        self.global_speech_cooldown = (self.global_speech_cooldown - dt).max(0.0);

        let player_fwd_xz = normalize_xz_or(world.player_forward, Vec2::new(0.0, -1.0));
        let player_right_xz = Vec2::new(-player_fwd_xz.y, player_fwd_xz.x);

        let follower_count = self
            .members
            .iter()
            .filter(|m| !m.downed && m.order == RecruitOrder::Follow)
            .count();

        self.positions_scratch.clear();
        for m in &self.members {
            self.positions_scratch.push((m.position, m.downed));
        }

        let mut shared = TickShared {
            world,
            ctx,
            cfg: &self.cfg,
            ai_cfg: &self.ai_cfg,
            lines_cfg: &self.lines_cfg,
            global_speech_cd: &mut self.global_speech_cooldown,
            positions_scratch: &mut self.positions_scratch,
            guard_anchor: self.guard_anchor,
            player_fwd_xz,
            player_right_xz,
            follower_count,
        };

        let mut follower_slot = 0usize;
        for (slot, member) in self.members.iter_mut().enumerate() {
            tick_member(
                member,
                slot,
                dt,
                move_body,
                events,
                nav,
                physics,
                &mut follower_slot,
                &mut shared,
            );
        }
    }
}

/// Runs one teammate through every phase in the original order; `return` replaces `continue`.
#[allow(clippy::too_many_arguments)]
fn tick_member(
    member: &mut MemberBody,
    slot: usize,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    events: &mut Vec<CompanionEvent>,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
    follower_slot: &mut usize,
    sh: &mut TickShared<'_, '_, '_>,
) {
    if member.downed {
        member.anim = super::types::CompanionAnim::Downed;
        member.target_id = None;
        member.flee_target_id = None;
        return;
    }

    let my_follow_slot = if member.order == RecruitOrder::Follow {
        let s = *follower_slot;
        *follower_slot += 1;
        s
    } else {
        0
    };

    member.attack_timer = (member.attack_timer - dt).max(0.0);
    member.in_combat_timer = (member.in_combat_timer - dt).max(0.0);
    member.retarget_timer -= dt;

    let mut targets = refresh_targets(member, sh);

    if follow_teleport(member, slot, my_follow_slot, move_body, sh) {
        return;
    }

    let sep = super::geometry::compute_separation(
        slot,
        member.position,
        sh.world.player,
        sh.positions_scratch.as_slice(),
    );

    if smart_phase(member, slot, sep, dt, move_body, nav, physics, events, sh) {
        return;
    }
    if scavenger_phase(member, slot, sep, &mut targets, dt, move_body, sh) {
        return;
    }
    if combat_phase(member, slot, sep, targets.active, dt, move_body, nav, physics, events, sh) {
        return;
    }

    order_movement(member, slot, my_follow_slot, sep, dt, move_body, nav, physics, sh);

    regen(member, dt, sh.cfg);

    sh.positions_scratch[slot].0 = member.position;
}
