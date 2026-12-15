use engine::render::{Camera, SkinnedBatch};
use glam::{Mat4, Vec3};

use super::super::super::state::{PlayerPose, SessionState};
use crate::attachment_view::AttachmentView;
use crate::backpack_view::BackpackView;
use crate::combat::Combat;
use crate::fp_weapon::{self, FpSway};
use crate::play::PlayState;
use crate::player_visual::PlayerVisual;

/// Drives the animator for the frame and returns the locomotion state used to pose the body.
pub(super) fn update_animator(
    pv: &mut PlayerVisual,
    pose: &PlayerPose,
    pose_frozen: bool,
    combat: Option<&Combat>,
    physics: &physics::PhysicsWorld,
) -> humanoid::Locomotion {
    pv.animator.set_car(false, 0.0, false); // new: DECISIONS 2026-11-24
    let loco = humanoid::Locomotion {
        speed: pose.horizontal_speed,
        on_floor: pose.on_floor,
        crouching: pose.crouching,
    };
    pv.animator.set_move_velocity(pose.velocity, pose.yaw);
    // The first-person body only casts a shadow, so the posture layers stay off there.
    if !pose.first_person && !pose_frozen {
        pv.animator.set_posture(
            pose.horizontal_speed,
            pose.crouching,
            pose.sprinting,
            pose.stamina_frac,
        );
        let health_frac = combat.map_or(1.0, |c| {
            if c.health.max() > 0.0 {
                c.health.current() / c.health.max()
            } else {
                1.0
            }
        });
        pv.animator.set_health(health_frac);
    }
    if !pose.first_person && !pose_frozen {
        pv.animator.set_water(pose.water_depth, pose.swimming, pose.horizontal_speed, pose.stamina_frac);
        pv.animator.set_ladder(pose.climbing, pose.on_rungs, pose.position.y);
        pv.animator.set_incline(pose.position, pose.on_floor && !pose.swimming && !pose.climbing);
    }
    if pose.on_floor && !pose.first_person && !pose.swimming && !pose_frozen {
        let (up, down) = {
            let c = humanoid::foot_ik::FootIkConfig::load_shared();
            (c.ray_up, c.ray_down)
        };
        pv.update_foot_ground(pose.position, pose.yaw, |p| {
            physics
                .raycast(Vec3::new(p.x, pose.position.y + up, p.z), Vec3::NEG_Y, up + down)
                .map(|h| humanoid::foot_ik::GroundHit { point: h.point, normal: h.normal })
        });
    }
    loco
}

/// Draws the third-person body, weapon attachments and backpack into `main` (and backpack shadow).
#[allow(clippy::too_many_arguments)]
pub(super) fn push_third_person<'a>(
    pv: &'a PlayerVisual,
    pose: &PlayerPose,
    body: &SkinnedBatch<'a>,
    weapon: Option<&SkinnedBatch<'a>>,
    weapon_world: Option<Mat4>,
    hide_body: bool,
    bones: &[Mat4],
    attachment_view: Option<&'a AttachmentView>,
    play_state: Option<&PlayState>,
    combat: Option<&Combat>,
    session: &SessionState,
    backpack_view: Option<&'a BackpackView>,
    main: &mut Vec<SkinnedBatch<'a>>,
    shadow: &mut Vec<SkinnedBatch<'a>>,
) {
    if !hide_body {
        main.push(SkinnedBatch {
            lod: 0,
            mesh: body.mesh,
            instances: body.instances.clone(),
        });
    }
    if let Some(w) = weapon.filter(|_| !hide_body) {
        main.push(SkinnedBatch {
            lod: 0,
            mesh: w.mesh,
            instances: w.instances.clone(),
        });
        if let (Some(av), Some(ww), Some(play_state)) = (attachment_view, weapon_world, play_state)
            && let Some(def) = play_state
                .gun
                .as_ref()
                .or_else(|| combat.and_then(|c| c.weapon_def()))
        {
            av.draw_batches(
                &def.id,
                play_state.equipped_mods(),
                &play_state.attachments,
                ww,
                main,
                Some(shadow),
            );
        }
    }
    // V10 P3 RG: a held shield shows on the left forearm.
    {
        let char_world = Mat4::from_translation(pose.position) * Mat4::from_rotation_y(pose.yaw);
        let bone_base = body.instances[0].bone_base as usize;
        if let Some(sh) = pv.shield_batch(char_world, bones, bone_base) {
            if !hide_body {
                main.push(SkinnedBatch {
                    lod: 0,
                    mesh: sh.mesh,
                    instances: sh.instances.clone(),
                });
            }
            shadow.push(sh);
        }
    }
    if let Some(bv) = backpack_view {
        let kind = session.test_backpack.or_else(|| {
            play_state.and_then(|p| crate::backpack_view::select_backpack(&p.inventory))
        });
        let char_world = Mat4::from_translation(pose.position) * Mat4::from_rotation_y(pose.yaw);
        let bone_base = body.instances[0].bone_base as usize;
        if let Some(pack_batch) = bv.draw_batch(pv, kind, pose.first_person, char_world, bones, bone_base) {
            if !hide_body {
                main.push(SkinnedBatch {
                    lod: 0,
                    mesh: pack_batch.mesh,
                    instances: pack_batch.instances.clone(),
                });
            }
            shadow.push(pack_batch);
        }
    }
}

/// Draws the first-person weapon (and its attachments) in front of the camera.
#[allow(clippy::too_many_arguments)]
pub(super) fn push_first_person<'a>(
    weapon: Option<&SkinnedBatch<'a>>,
    camera: &Camera,
    fp_sway: FpSway,
    physics: &physics::PhysicsWorld,
    attachment_view: Option<&'a AttachmentView>,
    play_state: Option<&PlayState>,
    combat: Option<&Combat>,
    main: &mut Vec<SkinnedBatch<'a>>,
) {
    if let Some(w) = weapon
        && let Some(def) = play_state
            .and_then(|p| p.gun.as_ref())
            .or_else(|| combat.and_then(|c| c.weapon_def()))
    {
        // First person: the weapon sits in front of the camera (Godot FirstPersonMount)
        let at = fp_weapon::fp_weapon_matrix_with_physics(camera, def, fp_sway, physics);
        main.push(SkinnedBatch {
            lod: 0,
            mesh: w.mesh,
            instances: vec![engine::render::SkinInstance::new(at, 0)],
        });
        if let (Some(av), Some(play_state)) = (attachment_view, play_state) {
            av.draw_batches(
                &def.id,
                play_state.equipped_mods(),
                &play_state.attachments,
                at,
                main,
                None,
            );
        }
    }
}
