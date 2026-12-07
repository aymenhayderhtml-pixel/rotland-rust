//! Per-member AI phases: target refresh, smart intent, scavenger flee, combat and regeneration.

use glam::{Vec2, Vec3};

use super::super::config::CompanionConfig;
use super::super::geometry::*;
use super::super::order_hold;
use super::super::smart_step::{execute_smart_intent, plan_smart_intent, try_ranged_shot};
use super::super::squad::MemberBody;
use super::super::targeting::*;
use super::super::tuning::*;
use super::super::types::{CompanionAnim, CompanionEvent, CompanionTarget};
use super::TickShared;
use crate::guild::recruits::{RecruitOrder, RecruitRole};

/// The two target ids carried between the targeting, scavenger and combat phases.
pub(super) struct Targets {
    pub(super) active: Option<CompanionTarget>,
    pub(super) flee: Option<CompanionTarget>,
}

/// Validates the active/flee targets and runs the staggered retarget search.
pub(super) fn refresh_targets(member: &mut MemberBody, sh: &TickShared<'_, '_, '_>) -> Targets {
    let world = sh.world;
    let cfg = sh.cfg;

    // Validate any active target against the live zombie list and order rules.
    let mut active = member.target_id.and_then(|id| find_zombie(world.zombies, id));
    if let Some(t) = active
        && !is_target_still_valid(member, t.position, world, cfg)
    {
        active = None;
    }
    if active.is_none() {
        member.target_id = None;
    }

    let mut flee = member.flee_target_id.and_then(|id| find_zombie(world.zombies, id));
    if let Some(ft) = flee
        && xz_dist(member.position, ft.position) > cfg.scavenger_flee_range * FLEE_ESCAPE_MULT
    {
        flee = None;
    }
    if flee.is_none() {
        member.flee_target_id = None;
        member.cornered_blocked = false;
    }

    // Staggered target search so teammates do not all scan on the same frame.
    if member.retarget_timer <= 0.0 {
        let period = cfg.retarget_seconds.max(0.0);
        member.retarget_timer = if period > 0.0 {
            (member.retarget_timer + period).clamp(0.0, period)
        } else {
            0.0
        };

        if member.role == RecruitRole::Scavenger && member.order != RecruitOrder::Stay {
            flee = find_nearest_zombie(world.zombies, member.position, cfg.scavenger_flee_range);
            member.flee_target_id = flee.map(|z| z.id);
            if flee.is_none() {
                member.target_id = None;
                active = None;
            }
        } else if active.is_none() {
            active = select_combat_target(member, world, cfg);
            member.target_id = active.map(|z| z.id);
        }
    }

    Targets { active, flee }
}

/// Plans and executes the smart tactical intent. Returns true when the member is handled.
#[allow(clippy::too_many_arguments)]
pub(super) fn smart_phase(
    member: &mut MemberBody,
    slot: usize,
    sep: Vec2,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
    events: &mut Vec<CompanionEvent>,
    sh: &mut TickShared<'_, '_, '_>,
) -> bool {
    if !sh.ctx.smart_enabled {
        return false;
    }
    plan_smart_intent(
        member,
        sh.world,
        sh.ctx,
        sh.ai_cfg,
        sh.lines_cfg,
        sh.global_speech_cd,
        physics,
        dt,
        events,
    );
    if execute_smart_intent(
        member,
        slot,
        sh.world,
        sh.cfg,
        sh.ai_cfg,
        sep,
        dt,
        move_body,
        nav,
        physics,
        events,
    ) {
        sh.positions_scratch[slot].0 = member.position;
        return true;
    }
    false
}

/// Scavenger flee vs cornered defense. Returns true when the member moved and is handled.
pub(super) fn scavenger_phase(
    member: &mut MemberBody,
    slot: usize,
    sep: Vec2,
    targets: &mut Targets,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    sh: &mut TickShared<'_, '_, '_>,
) -> bool {
    if member.role != RecruitRole::Scavenger || member.order == RecruitOrder::Stay {
        return false;
    }
    let Some(threat) = targets.flee else {
        return false;
    };
    let world = sh.world;
    let cfg = sh.cfg;
    let anchor = if member.order == RecruitOrder::Guard {
        world.camp
    } else {
        world.player
    };
    let dist_to_z = xz_dist(member.position, threat.position);
    let away = normalize_vec2_or(xz(member.position) - xz(threat.position), fallback_dir(slot));
    let to_anchor_vec = xz(anchor) - xz(member.position);
    let dist_to_anchor = to_anchor_vec.length();
    let to_anchor = normalize_vec2_or(to_anchor_vec, away);

    let cornered = dist_to_z <= cfg.attack_range
        && (dist_to_anchor <= PLAYER_SEPARATION + 0.5 // new: DECISIONS 2026-11-23
            || to_anchor.dot(away) < -0.5 // new: DECISIONS 2026-11-23
            || member.cornered_blocked);

    if cornered {
        targets.active = Some(threat);
        member.target_id = Some(threat.id);
        return false;
    }

    let flee_dir = if to_anchor.dot(away) > -0.2 {
        // new: DECISIONS 2026-11-23
        normalize_vec2_or(to_anchor + away, away)
    } else {
        away
    };
    let running = dist_to_z < cfg.scavenger_flee_range * FLEE_SPRINT_RATIO;
    let speed = if running { cfg.run_speed } else { cfg.walk_speed };
    let raw_step = flee_dir * (speed * dt) + sep * (cfg.walk_speed * dt);
    let step = clamp_guard_step(member, raw_step, world.camp, cfg);
    let before_dist = dist_to_z;
    apply_step(member, step, move_body);
    let after_dist = xz_dist(member.position, threat.position);
    member.cornered_blocked =
        dist_to_z <= cfg.attack_range && after_dist <= before_dist + 0.01; // new: DECISIONS 2026-11-23
    member.yaw = yaw_from_xz(flee_dir, member.yaw);
    member.anim = if running {
        CompanionAnim::Run
    } else {
        CompanionAnim::Walk
    };
    member.in_combat_timer = COMBAT_HEAL_DELAY;
    sh.positions_scratch[slot].0 = member.position;
    true
}

/// Attacks, closes distance or fires from range at the active target. Returns true when handled.
#[allow(clippy::too_many_arguments)]
pub(super) fn combat_phase(
    member: &mut MemberBody,
    slot: usize,
    sep: Vec2,
    target: Option<CompanionTarget>,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
    events: &mut Vec<CompanionEvent>,
    sh: &mut TickShared<'_, '_, '_>,
) -> bool {
    let Some(target) = target else {
        return false;
    };
    let world = sh.world;
    let cfg = sh.cfg;
    let ai_cfg = sh.ai_cfg;
    let ctx = sh.ctx;

    let to_target = xz(target.position) - xz(member.position);
    let dist = to_target.length();
    member.in_combat_timer = COMBAT_HEAL_DELAY;
    member.yaw = yaw_from_xz(to_target, member.yaw);

    if dist <= cfg.attack_range {
        member.anim = CompanionAnim::Attack;
        if member.attack_timer <= 0.0 {
            let damage = cfg.attack_damage(member.role, member.level);
            events.push(CompanionEvent::Hit {
                companion: member.id.clone(),
                zombie_id: target.id,
                damage,
            });
            member.attack_timer = cfg.attack_cooldown.max(0.0);
        }
        if !order_hold::holds_ground(member.order) && sep.length_squared() > EPSILON_SQ {
            let step = clamp_guard_step(member, sep * (cfg.walk_speed * dt), world.camp, cfg);
            apply_step(member, step, move_body);
        }
        sh.positions_scratch[slot].0 = member.position;
        return true;
    } else if ctx.allow_ranged
        && dist <= ai_cfg.ranged_range_m
        && try_ranged_shot(member, target, cfg, ai_cfg, events)
    {
        sh.positions_scratch[slot].0 = member.position;
        return true;
    } else if !order_hold::holds_ground(member.order) {
        let running = dist > cfg.run_distance;
        let speed = if running { cfg.run_speed } else { cfg.walk_speed };
        let desired_stop = (cfg.attack_range * 0.85).max(0.0); // new: DECISIONS 2026-11-23
        let move_dist = (dist - desired_stop).max(0.0).min(speed * dt);
        let dir = steer_xz_dir(member, target.position, dt, nav, physics);
        let raw_step = dir * move_dist + sep * (cfg.walk_speed * dt);
        let step = clamp_guard_step(member, raw_step, world.camp, cfg);
        apply_step(member, step, move_body);
        member.yaw = yaw_from_xz(dir, member.yaw);
        member.anim = if running {
            CompanionAnim::Run
        } else {
            CompanionAnim::Walk
        };
        sh.positions_scratch[slot].0 = member.position;
        return true;
    } else {
        member.target_id = None;
    }
    false
}

/// Out-of-combat passive regeneration.
pub(super) fn regen(member: &mut MemberBody, dt: f32, cfg: &CompanionConfig) {
    if member.in_combat_timer <= 0.0
        && member.target_id.is_none()
        && member.flee_target_id.is_none()
        && member.health < member.max_health
    {
        member.health = (member.health + cfg.heal_per_second.max(0.0) * dt).min(member.max_health);
    }
}
