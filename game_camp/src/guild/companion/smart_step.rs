//! Smart tactical step execution (S7) and context line triggers (S8) for one companion.

use glam::{Vec2, Vec3};

use crate::guild::recruits::RecruitRole;

use super::ai_config::CompanionAiConfig;
use super::bt::step_companion_bt;
use super::cover::{find_cover_point, has_cover_from};
use super::geometry::*;
use super::lines::{CompanionLinesConfig, FactMap, select_best_line};
use super::squad::MemberBody;
use super::targeting::find_nearest_zombie;
use super::tuning::*;
use super::types::{CompanionAnim, CompanionContext, CompanionEvent, CompanionTarget, CompanionWorld};
use super::utility::{CompanionIntent, UtilityInput, evaluate_utility};

const FLEE_SPRINT_MULT: f32 = 1.5;

/// Updates speaker timers, runs utility scoring + `bonsai-bt`, and triggers S8 context lines.
#[allow(clippy::too_many_arguments)]
pub(super) fn plan_smart_intent(
    member: &mut MemberBody,
    world: &CompanionWorld<'_>,
    ctx: &CompanionContext<'_>,
    ai_cfg: &CompanionAiConfig,
    lines_cfg: &CompanionLinesConfig,
    global_speech_cd: &mut f32,
    physics: Option<&physics::PhysicsWorld>,
    dt: f32,
    events: &mut Vec<CompanionEvent>,
) -> CompanionIntent {
    member.speaker.tick(dt);
    member.bubble.tick(dt);

    let nearest_member = find_nearest_zombie(world.zombies, member.position, ai_cfg.ranged_range_m * 1.5);
    let nearest_player = find_nearest_zombie(world.zombies, world.player, ai_cfg.protect_player_radius_m);
    let nearest_dist = nearest_member.map(|z| xz_dist(member.position, z.position));
    let nearest_player_dist = nearest_player.map(|z| xz_dist(world.player, z.position));

    if let Some(threat) = nearest_member {
        if member.cover_spot.is_none_or(|c| xz_dist(member.position, c) > ai_cfg.cover_search_radius_m) {
            member.cover_spot = find_cover_point(
                member.position,
                threat.position,
                ai_cfg.cover_search_radius_m,
                ai_cfg.cover_safe_offset_m,
                ctx.cover_candidates,
                physics,
            );
        }
        member.in_cover = member.cover_spot.is_some_and(|c| {
            xz_dist(member.position, c) <= STOP_RADIUS + 0.35
                && has_cover_from(member.position, threat.position, physics)
        });
    } else {
        member.cover_spot = None;
        member.in_cover = false;
    }

    let hp_frac = if member.max_health > 0.0 {
        (member.health / member.max_health).clamp(0.0, 1.0)
    } else {
        0.0
    };

    let input = UtilityInput {
        role: member.role,
        order: member.order,
        hp_fraction: hp_frac,
        mag_ammo: member.mag_ammo,
        mag_size: ai_cfg.mag_size,
        reserve_ammo: member.reserve_ammo,
        medkits: member.medkits,
        nearest_zombie_dist_m: nearest_dist,
        nearest_zombie_to_player_dist_m: nearest_player_dist,
        player_hp_fraction: ctx.player_health_frac,
        has_cover_nearby: member.cover_spot.is_some(),
        in_cover: member.in_cover,
        current_intent: member.intent,
        is_reloading: member.reload_timer > 0.0,
        is_healing: member.heal_timer > 0.0,
    };

    let (scored_intent, _) = evaluate_utility(&input, ai_cfg);
    let prev_intent = member.intent;
    let chosen = step_companion_bt(&mut member.bt, member.downed, scored_intent, member.in_cover, dt);
    member.intent = chosen;

    if chosen != CompanionIntent::Reload {
        member.reload_timer = 0.0;
    }
    if chosen != CompanionIntent::Heal {
        member.heal_timer = 0.0;
    }

    maybe_speak(
        member,
        prev_intent,
        world,
        ctx,
        hp_frac,
        ai_cfg,
        lines_cfg,
        global_speech_cd,
        events,
    );

    chosen
}

/// Executes `Retreat`, `Heal`, `Reload`, `Protect`, or `TakeCover`. Returns `true` if handled.
#[allow(clippy::too_many_arguments)]
pub(super) fn execute_smart_intent(
    member: &mut MemberBody,
    slot: usize,
    world: &CompanionWorld<'_>,
    cfg: &super::config::CompanionConfig,
    ai_cfg: &CompanionAiConfig,
    sep: Vec2,
    dt: f32,
    move_body: &mut dyn FnMut(Vec3, Vec3) -> Vec3,
    nav: Option<&dyn game_core::nav::NavQuery>,
    physics: Option<&physics::PhysicsWorld>,
    events: &mut Vec<CompanionEvent>,
) -> bool {
    match member.intent {
        CompanionIntent::Retreat => {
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
        CompanionIntent::Heal => {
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
        CompanionIntent::Reload => {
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
        CompanionIntent::TakeCover => {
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
        CompanionIntent::Protect => {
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
        CompanionIntent::CombatOrOrder => false,
    }
}

/// Fires a ranged shot if `mag_ammo > 0` and `attack_timer <= 0`.
pub(super) fn try_ranged_shot(
    member: &mut MemberBody,
    target: CompanionTarget,
    cfg: &super::config::CompanionConfig,
    ai_cfg: &CompanionAiConfig,
    events: &mut Vec<CompanionEvent>,
) -> bool {
    if member.mag_ammo == 0 {
        return false;
    }
    member.yaw = yaw_from_xz(xz(target.position) - xz(member.position), member.yaw);
    member.anim = CompanionAnim::Attack;
    member.in_combat_timer = COMBAT_HEAL_DELAY;
    if member.attack_timer <= 0.0 {
        member.mag_ammo -= 1;
        let dmg = cfg.attack_damage(member.role, member.level) * ai_cfg.ranged_damage_multiplier;
        events.push(CompanionEvent::Hit {
            companion: member.id.clone(),
            zombie_id: target.id,
            damage: dmg,
        });
        member.attack_timer = ai_cfg.ranged_cooldown_s.max(0.1);
    }
    true
}

#[allow(clippy::too_many_arguments)]
fn maybe_speak(
    member: &mut MemberBody,
    prev_intent: CompanionIntent,
    world: &CompanionWorld<'_>,
    ctx: &CompanionContext<'_>,
    hp_frac: f32,
    ai_cfg: &CompanionAiConfig,
    lines_cfg: &CompanionLinesConfig,
    global_speech_cd: &mut f32,
    events: &mut Vec<CompanionEvent>,
) {
    if *global_speech_cd > 0.0 || member.speaker.speaker_cooldown > 0.0 {
        return;
    }

    let total_ammo = member.mag_ammo + member.reserve_ammo;
    let low_threshold = ((ai_cfg.mag_size as f32) * ai_cfg.low_ammo_fraction).ceil() as u32;
    let zombies_near = world
        .zombies
        .iter()
        .filter(|z| xz_dist(member.position, z.position) <= ai_cfg.ranged_range_m)
        .count();

    let event_key: Option<&'static str> = if member.intent != prev_intent {
        match member.intent {
            CompanionIntent::Reload => Some("reloading"),
            CompanionIntent::Heal => Some("healing"),
            CompanionIntent::Retreat => Some("retreating"),
            CompanionIntent::TakeCover => Some("taking_cover"),
            CompanionIntent::Protect => Some("protecting"),
            CompanionIntent::CombatOrOrder => None,
        }
    } else if ctx.has_brute_near {
        Some("spotted_brute")
    } else if total_ammo == 0 && zombies_near > 0 {
        Some("out_of_ammo")
    } else if member.mag_ammo <= low_threshold && zombies_near > 0 {
        Some("low_ammo")
    } else if zombies_near >= 5 {
        Some("spotted_horde")
    } else if ctx.player_health_frac <= 0.35 && zombies_near > 0 {
        Some("player_low_hp")
    } else if ctx.is_storm {
        Some("weather_storm")
    } else if ctx.is_night {
        Some("night_time")
    } else {
        None
    };

    let Some(ev) = event_key else {
        return;
    };

    let mut facts = FactMap::new();
    facts.set_text("event", ev);
    facts.set_text(
        "role",
        match member.role {
            RecruitRole::Fighter => "fighter",
            RecruitRole::Guard => "guard",
            RecruitRole::Scavenger => "scavenger",
        },
    );
    facts.set_num("hp_frac", hp_frac);
    facts.set_num("player_hp_frac", ctx.player_health_frac);
    facts.set_num("zombies_near", zombies_near as f32);
    facts.set_bool("in_cover", member.in_cover);
    facts.set_bool("has_brute", ctx.has_brute_near);
    facts.set_bool("is_storm", ctx.is_storm);
    facts.set_bool("is_night", ctx.is_night);

    if let Some(matched) = select_best_line(lines_cfg, &facts, &mut member.speaker, ai_cfg.speaker_cooldown_s) {
        member.bubble.say(matched.text.clone(), ai_cfg.bubble_duration_s, ai_cfg.bubble_fade_s);
        *global_speech_cd = ai_cfg.global_cooldown_s.max(0.0);
        events.push(CompanionEvent::Spoke {
            companion: member.id.clone(),
            line: matched.text,
        });
    }
}
