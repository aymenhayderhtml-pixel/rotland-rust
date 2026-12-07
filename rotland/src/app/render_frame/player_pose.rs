//! Player posing and batching for car driving, boat rowing, horse riding, and on-foot/first-person play.

use engine::render::{Camera, SkinnedBatch};
use glam::{Mat4, Vec3};

use super::super::state::{ActorsState, PlayerPose, SessionState};
use super::boat_pose;
use crate::attachment_view::AttachmentView;
use crate::backpack_view::BackpackView;
use crate::combat::Combat;
use crate::fp_weapon::{self, FpSway};
use crate::play::PlayState;
use crate::player_visual::PlayerVisual;

/// Returns the driven car's world matrix, steer angle, and flipped flag if the player is driving.
pub(super) fn driven_car(actors: &ActorsState) -> Option<(Mat4, f32, bool)> {
    actors
        .riding
        .car_id()
        .and(actors.cars.as_ref())
        .and_then(|c| c.driven_car())
        .map(|car| {
            let world = Mat4::from_rotation_translation(car.body.rotation, car.body.position);
            (world, car.body.steer_angle, car.body.is_flipped())
        })
}

/// Poses the player seated in a driven car.
pub(super) fn pose_car<'a>(
    player_visual: &'a mut Option<PlayerVisual>,
    player_pose: Option<PlayerPose>,
    car_world: Mat4,
    steer: f32,
    flipped: bool,
    last_dt: f32,
    bones: &mut Vec<Mat4>,
    main: &mut Vec<SkinnedBatch<'a>>,
    shadow: &mut Vec<SkinnedBatch<'a>>,
) {
    if let (Some(pv), Some(pose)) = (player_visual.as_mut(), player_pose)
        && !pose.first_person
    {
        pv.animator.set_car(true, steer, flipped);
        let cfg = humanoid::car_anim::CarAnimConfig::load_shared();
        let seat = humanoid::car_anim::seat_world(car_world, cfg);
        let loco = humanoid::Locomotion {
            speed: 0.0, // new: DECISIONS 2026-11-24
            on_floor: true,
            crouching: false,
        };
        let (body, _weapon) = pv.pose_world(last_dt, seat, loco, bones, false);
        main.push(SkinnedBatch {
            mesh: body.mesh,
            instances: body.instances.clone(),
        });
        shadow.push(body);
    }
}

/// Poses the player seated in a boat (motor or rowing).
pub(super) fn pose_rower<'a>(
    player_visual: &'a mut Option<PlayerVisual>,
    player_pose: Option<PlayerPose>,
    seat: boat_pose::RowerSeat,
    last_dt: f32,
    bones: &mut Vec<Mat4>,
    main: &mut Vec<SkinnedBatch<'a>>,
    shadow: &mut Vec<SkinnedBatch<'a>>,
) {
    // Rowing: seated in the boat facing the stern, playing the rowing clip (R49-06b)
    if let (Some(pv), Some(pose)) = (player_visual.as_mut(), player_pose)
        && !pose.first_person
    {
        boat_pose::drive_seat_clip(&mut pv.animator, seat.clip);
        let loco = humanoid::Locomotion {
            speed: 0.0,
            on_floor: true,
            crouching: false,
        };
        let (body, _weapon) = pv.pose_world(last_dt, seat.world, loco, bones, false);
        main.push(SkinnedBatch {
            mesh: body.mesh,
            instances: body.instances.clone(),
        });
        shadow.push(body);
    }
}

/// Poses the player seated on the tamed horse's saddle (with saddle weapon if drawn).
pub(super) fn pose_rider<'a>(
    player_visual: &'a mut Option<PlayerVisual>,
    player_pose: Option<PlayerPose>,
    seat: Mat4,
    clip: &'static str,
    upper: Option<&'static str>,
    hit_paused: bool,
    last_dt: f32,
    bones: &mut Vec<Mat4>,
    main: &mut Vec<SkinnedBatch<'a>>,
    shadow: &mut Vec<SkinnedBatch<'a>>,
) {
    if let (Some(pv), Some(pose)) = (player_visual.as_mut(), player_pose)
        && !pose.first_person
    {
        boat_pose::drive_seat_clip(&mut pv.animator, clip);
        pv.animator.set_aim_pose(upper);
        let loco = humanoid::Locomotion {
            speed: 0.0,
            on_floor: true,
            crouching: false,
        };
        // The weapon is drawn in the rider's hand (R53-11: the saddle fight shows the pistol or knife)
        let anim_dt = if hit_paused { 0.0 } else { last_dt };
        let (body, weapon) = pv.pose_world(anim_dt, seat, loco, bones, true);
        main.push(SkinnedBatch {
            mesh: body.mesh,
            instances: body.instances.clone(),
        });
        shadow.push(body);
        if let Some(w) = weapon {
            main.push(SkinnedBatch {
                mesh: w.mesh,
                instances: w.instances.clone(),
            });
            shadow.push(w);
        }
    }
}

/// Split-borrowed inputs for posing the player on foot or in first person.
pub(super) struct OnFootCtx<'a, 'b> {
    pub player_visual: &'a mut Option<PlayerVisual>,
    pub player_pose: Option<PlayerPose>,
    pub player: Vec3,
    pub combat: Option<&'b Combat>,
    pub camera_rig: Option<&'b game::CameraRig>,
    pub backpack_view: Option<&'a BackpackView>,
    pub fp_sway: FpSway,
    pub hit_paused: bool,
    pub physics: &'b physics::PhysicsWorld,
    pub camera: &'b Camera,
    pub bones: &'b mut Vec<Mat4>,
    pub attachment_view: Option<&'a AttachmentView>,
    pub play_state: Option<&'b PlayState>,
    pub session: &'b SessionState,
}

/// Poses the on-foot player body, backpack, attachments, and first-person weapon mount.
pub(super) fn pose_on_foot<'a>(
    ctx: OnFootCtx<'a, '_>,
    main: &mut Vec<SkinnedBatch<'a>>,
    shadow: &mut Vec<SkinnedBatch<'a>>,
) {
    let (Some(pv), Some(pose)) = (ctx.player_visual.as_mut(), ctx.player_pose) else {
        return;
    };
    pv.animator.set_car(false, 0.0, false); // new: DECISIONS 2026-11-24
    let loco = humanoid::Locomotion {
        speed: pose.horizontal_speed,
        on_floor: pose.on_floor,
        crouching: pose.crouching,
    };
    pv.animator.set_move_velocity(pose.velocity, pose.yaw);
    // The first-person body only casts a shadow, so the posture layers stay off there.
    let pose_frozen = ctx.session.anim_shot.is_pose_frozen();
    if !pose.first_person && !pose_frozen {
        pv.animator.set_posture(
            pose.horizontal_speed,
            pose.crouching,
            pose.sprinting,
            pose.stamina_frac,
        );
        let health_frac = ctx.combat.map_or(1.0, |c| {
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
        let physics = ctx.physics;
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
    // The player's yaw already uses the model's facing (checked in a screenshot: no extra turn)
    let anim_dt = if pose_frozen || ctx.hit_paused { 0.0 } else { ctx.session.last_dt };
    let (base, weapon_world) = pv.update_pose(anim_dt, pose.position, pose.yaw, loco, ctx.bones);
    let (body, weapon) = pv.build_pose(pose.position, pose.yaw, base, weapon_world);
    // A wall close behind the third-person camera would put the camera inside the body: the
    // body, its weapon and backpack are not drawn then (their shadows stay). R47-03.
    let hide_body = !pose.first_person
        && ctx.camera_rig.is_some_and(|rig| {
            game::camera_rig::body_hidden(rig.spring_length_at(&ctx.player, ctx.physics))
        });
    // First person: the body only casts its shadow (like Godot's shadows-only body)
    if !pose.first_person {
        if !hide_body {
            main.push(SkinnedBatch {
                mesh: body.mesh,
                instances: body.instances.clone(),
            });
        }
        if let Some(w) = weapon.as_ref().filter(|_| !hide_body) {
            main.push(SkinnedBatch {
                mesh: w.mesh,
                instances: w.instances.clone(),
            });
            if let (Some(av), Some(ww), Some(play_state)) = (
                ctx.attachment_view,
                weapon_world,
                ctx.play_state,
            ) && let Some(def) = play_state
                .gun
                .as_ref()
                .or_else(|| ctx.combat.and_then(|c| c.weapon_def()))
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
        if let Some(bv) = ctx.backpack_view {
            let kind = ctx.session.test_backpack.or_else(|| {
                ctx.play_state
                    .and_then(|p| crate::backpack_view::select_backpack(&p.inventory))
            });
            let char_world = Mat4::from_translation(pose.position) * Mat4::from_rotation_y(pose.yaw);
            let bone_base = body.instances[0].bone_base as usize;
            if let Some(pack_batch) =
                bv.draw_batch(pv, kind, pose.first_person, char_world, ctx.bones, bone_base)
            {
                if !hide_body {
                    main.push(SkinnedBatch {
                        mesh: pack_batch.mesh,
                        instances: pack_batch.instances.clone(),
                    });
                }
                shadow.push(pack_batch);
            }
        }
    } else if let Some(w) = &weapon
        && let Some(def) = ctx
            .play_state
            .and_then(|p| p.gun.as_ref())
            .or_else(|| ctx.combat.and_then(|c| c.weapon_def()))
    {
        // First person: the weapon sits in front of the camera (Godot FirstPersonMount)
        let at = fp_weapon::fp_weapon_matrix_with_physics(
            ctx.camera,
            def,
            ctx.fp_sway,
            ctx.physics,
        );
        main.push(SkinnedBatch {
            mesh: w.mesh,
            instances: vec![engine::render::SkinInstance::new(at, 0)],
        });
        if let (Some(av), Some(play_state)) = (ctx.attachment_view, ctx.play_state) {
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
    shadow.push(body);
    shadow.extend(weapon);
}
