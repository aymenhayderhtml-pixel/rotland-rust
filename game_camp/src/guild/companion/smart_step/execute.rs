//! Per-intent smart-step execution helpers for one companion.

use glam::{Vec2, Vec3};

use super::super::ai_config::CompanionAiConfig;
use super::super::config::CompanionConfig;
use super::super::geometry::*;
use super::super::squad::MemberBody;
use super::super::targeting::find_nearest_zombie;
use super::super::tuning::*;
use super::super::types::{CompanionAnim, CompanionEvent, CompanionWorld};
use super::FLEE_SPRINT_MULT;
use super::try_ranged_shot;

/// Runs the `Retreat` intent. Returns `true` if handled.
#[allow(clippy::too_many_arguments)]
pub(super) fn retreat(
    member: &mut MemberBody,
    slot: usize,
    world: &CompanionWorld<'_>,
    cfg: &CompanionConfig,
    ai_cfg: &CompanionAiConfig,
    sep: Vec2,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
) -> bool {
    if let Some(threat) = find_nearest_zombie(world.zombies, member.position, ai_cfg.retreat_danger_radius_m * FLEE_SPRINT_MULT) {
        let away = normalize_vec2_or(
            xz(member.position) - xz(threat.position),
            fallback_dir(slot),
        );
        let to_player = normalize_vec2_or(xz(world.player) - xz(member.position), away);
        let dir = normalize_vec2_or(away + to_player * 0.5, away);
        let step = clamp_guard_step(
            member,
            dir * (cfg.run_speed * dt) + sep * (cfg.walk_speed * dt),
            world.camp,
            cfg,
        );
        apply_step(member, step, move_body);
        member.yaw = yaw_from_xz(dir, member.yaw);
        member.anim = CompanionAnim::Run;
        member.in_combat_timer = COMBAT_HEAL_DELAY;
        return true;
    }
    false
}

/// Runs the `Heal` intent. Returns `true` if handled.
#[allow(clippy::too_many_arguments)]
pub(super) fn heal(
    member: &mut MemberBody,
    slot: usize,
    world: &CompanionWorld<'_>,
    cfg: &CompanionConfig,
    ai_cfg: &CompanionAiConfig,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
) -> bool {
    if let Some(threat) = find_nearest_zombie(world.zombies, member.position, ai_cfg.heal_safe_distance_m)
        && !member.in_cover
    {
        let away = normalize_vec2_or(xz(member.position) - xz(threat.position), fallback_dir(slot));
        let step = clamp_guard_step(member, away * (cfg.walk_speed * dt), world.camp, cfg);
        apply_step(member, step, move_body);
        member.yaw = yaw_from_xz(away, member.yaw);
        member.anim = CompanionAnim::Walk;
        return true;
    }
    member.nav_path.reset();
    member.anim = CompanionAnim::Idle;
    member.heal_timer += dt;
    if member.heal_timer >= ai_cfg.heal_duration_s && member.medkits > 0 {
        member.medkits -= 1;
        let restore = member.max_health * ai_cfg.heal_amount_fraction;
        member.health = (member.health + restore).min(member.max_health);
        member.heal_timer = 0.0;
        member.bt.blackboard_mut().heal_done = true;
    }
    true
}

/// Runs the `Reload` intent. Returns `true` if handled.
#[allow(clippy::too_many_arguments)]
pub(super) fn reload(
    member: &mut MemberBody,
    world: &CompanionWorld<'_>,
    cfg: &CompanionConfig,
    ai_cfg: &CompanionAiConfig,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
) -> bool {
    if let Some(cover) = member.cover_spot
        && xz_dist(member.position, cover) > STOP_RADIUS
    {
        let dir = steer_xz_dir(member, cover, dt, nav, physics);
        let step = clamp_guard_step(member, dir * (cfg.walk_speed * dt), world.camp, cfg);
        apply_step(member, step, move_body);
        member.yaw = yaw_from_xz(dir, member.yaw);
        member.anim = CompanionAnim::Walk;
    } else {
        member.nav_path.reset();
        member.anim = CompanionAnim::Idle;
    }
    member.reload_timer += dt;
    if member.reload_timer >= ai_cfg.reload_duration_s && member.reserve_ammo > 0 {
        let needed = ai_cfg.mag_size.saturating_sub(member.mag_ammo);
        let loaded = needed.min(member.reserve_ammo);
        member.mag_ammo += loaded;
        member.reserve_ammo -= loaded;
        member.reload_timer = 0.0;
        member.bt.blackboard_mut().reload_done = true;
    }
    true
}

/// Runs the `TakeCover` intent. Returns `true` if handled.
#[allow(clippy::too_many_arguments)]
pub(super) fn take_cover(
    member: &mut MemberBody,
    world: &CompanionWorld<'_>,
    cfg: &CompanionConfig,
    ai_cfg: &CompanionAiConfig,
    sep: Vec2,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
    events: &mut Vec<CompanionEvent>,
) -> bool {
    if let Some(cover) = member.cover_spot {
        let dist = xz_dist(member.position, cover);
        if dist > STOP_RADIUS {
            let dir = steer_xz_dir(member, cover, dt, nav, physics);
            let step = clamp_guard_step(
                member,
                dir * (cfg.run_speed * dt).min(dist) + sep * (cfg.walk_speed * dt),
                world.camp,
                cfg,
            );
            apply_step(member, step, move_body);
            member.yaw = yaw_from_xz(dir, member.yaw);
            member.anim = CompanionAnim::Run;
        } else {
            member.nav_path.reset();
            member.in_cover = true;
            member.anim = CompanionAnim::Idle;
            if let Some(target) = find_nearest_zombie(world.zombies, member.position, ai_cfg.ranged_range_m) {
                try_ranged_shot(member, target, cfg, ai_cfg, events);
            }
        }
        return true;
    }
    false
}

/// Runs the `Protect` intent. Returns `true` if handled.
#[allow(clippy::too_many_arguments)]
pub(super) fn protect(
    member: &mut MemberBody,
    world: &CompanionWorld<'_>,
    cfg: &CompanionConfig,
    ai_cfg: &CompanionAiConfig,
    sep: Vec2,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
    events: &mut Vec<CompanionEvent>,
) -> bool {
    if let Some(threat) = find_nearest_zombie(world.zombies, world.player, ai_cfg.protect_player_radius_m) {
        member.target_id = Some(threat.id);
        let dist = xz_dist(member.position, threat.position);
        member.yaw = yaw_from_xz(xz(threat.position) - xz(member.position), member.yaw);
        member.in_combat_timer = COMBAT_HEAL_DELAY;
        if dist <= cfg.attack_range {
            member.anim = CompanionAnim::Attack;
            if member.attack_timer <= 0.0 {
                events.push(CompanionEvent::Hit {
                    companion: member.id.clone(),
                    zombie_id: threat.id,
                    damage: cfg.attack_damage(member.role, member.level),
                });
                member.attack_timer = cfg.attack_cooldown.max(0.0);
            }
        } else if member.mag_ammo > 0 && dist <= ai_cfg.ranged_range_m {
            try_ranged_shot(member, threat, cfg, ai_cfg, events);
        } else {
            let dir = steer_xz_dir(member, threat.position, dt, nav, physics);
            let step = clamp_guard_step(
                member,
                dir * (cfg.run_speed * dt) + sep * (cfg.walk_speed * dt),
                world.camp,
                cfg,
            );
            apply_step(member, step, move_body);
            member.anim = CompanionAnim::Run;
        }
        return true;
    }
    false
}
