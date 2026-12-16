//! Player posing and batching for car driving, boat rowing, horse riding, and on-foot/first-person play.

use engine::render::{Camera, SkinnedBatch};
use glam::{Mat4, Vec3};

use super::super::state::{ActorsState, PlayerPose, SessionState};
use super::boat_pose;
use crate::attachment_view::AttachmentView;
use crate::backpack_view::BackpackView;
use crate::combat::Combat;
use crate::fp_weapon::FpSway;
use crate::play::PlayState;
use crate::player_visual::PlayerVisual;

mod on_foot;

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
            lod: 0,
            mesh: body.mesh,
            instances: body.instances.clone(),
        });
        shadow.push(body);
    }
}

/// The motorbike's world matrix and steer angle when the player rides one (V1).
pub(super) fn driven_bike(actors: &ActorsState) -> Option<(Mat4, f32)> {
    let id = actors.riding.bike_id()?;
    let bikes = actors.bikes.as_ref()?;
    let bike = bikes.get(id)?;
    // While climbing on, the rider walks the mount path up to the seat (V1 mount)
    let world = match &bikes.mount {
        Some(m) => game::mount_rider_world(m, bike.position(), bike.yaw(), bikes.config.mount_arc_m),
        None => bike.rider_world(),
    };
    Some((world, bike.motion.steer))
}

/// Poses the player seated on the motorbike, reusing the seated driver clips (V1).
pub(super) fn pose_bike<'a>(
    player_visual: &'a mut Option<PlayerVisual>,
    player_pose: Option<PlayerPose>,
    bike_world: Mat4,
    steer: f32,
    last_dt: f32,
    bones: &mut Vec<Mat4>,
    main: &mut Vec<SkinnedBatch<'a>>,
    shadow: &mut Vec<SkinnedBatch<'a>>,
) {
    if let (Some(pv), Some(pose)) = (player_visual.as_mut(), player_pose)
        && !pose.first_person
    {
        pv.animator.set_car(true, steer, false);
        pv.animator.set_hand_goals(Some(humanoid::hand_goals::HandGripConfig::load_shared().bike.goals()));
        let loco = humanoid::Locomotion {
            speed: 0.0,
            on_floor: true,
            crouching: false,
        };
        let (body, _weapon) = pv.pose_world(last_dt, bike_world, loco, bones, false);
        main.push(SkinnedBatch {
            lod: 0,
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
            lod: 0,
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
        pv.animator.set_hand_goals(Some(humanoid::hand_goals::HandGripConfig::load_shared().horse.goals()));
        let loco = humanoid::Locomotion {
            speed: 0.0,
            on_floor: true,
            crouching: false,
        };
        // The weapon is drawn in the rider's hand (R53-11: the saddle fight shows the pistol or knife)
        let anim_dt = if hit_paused { 0.0 } else { last_dt };
        let (body, weapon) = pv.pose_world(anim_dt, seat, loco, bones, true);
        main.push(SkinnedBatch {
            lod: 0,
            mesh: body.mesh,
            instances: body.instances.clone(),
        });
        shadow.push(body);
        if let Some(w) = weapon {
            main.push(SkinnedBatch {
                lod: 0,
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
    let pose_frozen = ctx.session.anim_shot.is_pose_frozen();
    let loco = on_foot::update_animator(pv, &pose, pose_frozen, ctx.combat, ctx.physics);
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
        on_foot::push_third_person(
            &*pv,
            &pose,
            &body,
            weapon.as_ref(),
            weapon_world,
            hide_body,
            &*ctx.bones,
            ctx.attachment_view,
            ctx.play_state,
            ctx.combat,
            ctx.session,
            ctx.backpack_view,
            main,
            shadow,
        );
    } else {
        on_foot::push_first_person(
            weapon.as_ref(),
            ctx.camera,
            ctx.fp_sway,
            ctx.physics,
            ctx.attachment_view,
            ctx.play_state,
            ctx.combat,
            main,
        );
    }
    shadow.push(body);
    shadow.extend(weapon);
}
