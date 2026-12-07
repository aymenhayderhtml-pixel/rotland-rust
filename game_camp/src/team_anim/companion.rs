//! Companion branch of [`super::plan_npc_anim`].

use glam::Vec3;

use crate::guild::companion::CompanionAnim;

use super::{
    resolve_velocity, NpcAnimInput, NpcAnimPlan, NpcAnimTrack, TeamAnimConfig,
};

/// Maps a companion's animation state onto animator parameters and one-shot triggers.
pub(super) fn plan_companion_anim<'a>(
    cfg: &'a TeamAnimConfig,
    input: &NpcAnimInput<'a>,
    track: &mut NpcAnimTrack,
    anim: CompanionAnim,
    lod_interval: f32,
) -> NpcAnimPlan<'a> {
    let role_cfg = cfg.role_config(input.role);
    let weapon = role_cfg.map(|r| r.weapon.as_str());
    let planar_vel = Vec3::new(input.velocity.x, 0.0, input.velocity.z);
    let vel_speed = planar_vel.length();

    let downed = anim == CompanionAnim::Downed;
    let play_die = downed && !track.was_downed;
    let reset_alive = !downed && track.was_downed;
    track.was_downed = downed;

    let attacking = anim == CompanionAnim::Attack;
    let attack_started = attacking && !track.was_attacking;
    track.was_attacking = attacking;

    if downed {
        return NpcAnimPlan {
            weapon,
            aiming: false,
            gun_fired: false,
            action_clip: None,
            play_die,
            reset_alive,
            held_pose: None,
            move_velocity: Vec3::ZERO,
            move_speed: 0.0,
            yaw: input.yaw,
            lod_interval,
        };
    }

    let is_ranged = role_cfg.is_some_and(|r| r.is_ranged);
    let aiming = input.aiming_at_target || (is_ranged && attacking);
    let gun_fired = input.just_fired || (is_ranged && attack_started);
    let action_clip = if input.just_hit {
        Some((cfg.hit_clip.as_str(), cfg.hit_speed))
    } else if attack_started {
        role_cfg.map(|r| (r.attack_clip.as_str(), r.attack_speed))
    } else {
        None
    };

    let fallback_speed = match anim {
        CompanionAnim::Walk => cfg.walk_speed,
        CompanionAnim::Run => cfg.run_speed,
        CompanionAnim::Idle | CompanionAnim::Attack | CompanionAnim::Downed => 0.0,
    };
    let (move_velocity, move_speed) =
        resolve_velocity(planar_vel, vel_speed, fallback_speed, input.yaw);

    NpcAnimPlan {
        weapon,
        aiming,
        gun_fired,
        action_clip,
        play_die,
        reset_alive,
        held_pose: None,
        move_velocity,
        move_speed,
        yaw: input.yaw,
        lod_interval,
    }
}
