//! Wild herds and the tamed horse per frame (R51-06a, R51-06b): gives the horses the player's state,
//! the ground and the physics, places the `--horse=` test poses once the herds exist, and the
//! renderer draws `HorseView` (render_frame).

use game::DamageInfo;
use game::horses::danger::{get_up_seconds, throw_damage};
use glam::Vec3;

use super::state::{ActorsState, PlaySide, RenderState, WorldState};
use crate::horse_danger::react;
use crate::horse_tame_play::run::{self, TameRun};
use crate::horse_tame_play::{TestPose, nearest_wild};
use crate::horse_view::{HorseFrame, PlayerHorseState};

/// Seconds a test pose waits for the herds before it gives up.
// new: DECISIONS 2026-12-01 (test pose wait for the herds to spawn)
const POSE_WAIT_S: f32 = 20.0;
/// How far from the player a real horse may be for a test pose to use it.
// new: DECISIONS 2026-12-01 (test pose search radius)
const POSE_SEARCH_M: f32 = 120.0;

/// Steps the wild herds and the tamed horse. Does nothing until the world and the horse view exist.
pub(super) fn step_horses(dt: f32, render: &RenderState, play: &mut PlaySide, actors: &mut ActorsState, world: &WorldState) {
    place_pending(dt, play, actors, world);
    crate::horse_ride::drive::keep_alive(actors);
    let Some(wgen) = world.world_gen.as_deref() else { return };
    let zombies = zombie_positions(actors);
    let Some(view) = actors.horses.as_mut() else { return };
    let player = actors.player;
    let pc = actors.player_ctrl.as_ref().map_or_else(PlayerHorseState::default, |p| PlayerHorseState {
        crouch: p.crouching,
        sprint: p.is_sprinting,
        speed: p.horizontal_speed(),
    });
    // The camera's forward: the tamed horse never appears in front of the view
    let camera_forward = render.camera.forward();
    // The feet follow the terrain (the generator's height, the same as the ground chunks)
    let ground = |x: f32, z: f32| world.height(x, z);
    let on_surface = {
        let indoors = wgen.indoors(player.x, player.z);
        let in_boat = actors.riding.boat_id().is_some() || actors.climb.is_active();
        crate::horse_tame_play::follow::surface_ok(player.y, ground(player.x, player.z), indoors, in_boat)
    };
    let ridden = actors.riding.horse_id().is_some() || view.sim.ride_phase.is_busy();
    let frame = HorseFrame {
        dt,
        player,
        pc,
        camera_forward,
        on_surface,
        ridden,
        wgen,
        ground: &ground,
        physics: &world.physics,
        mover: crate::horse_tame_play::follow::horse_mover(),
    };
    view.update(&frame);
    react::flee_move(&mut view.sim, &frame, &zombies);
    react::run(&mut view.sim, dt, &zombies);
    // Health events become one toast each (R53-09); the list is emptied here
    let notes = crate::horse_danger::notice::take_notices(&mut view.sim.danger_events);
    if let Some(play_state) = play.play.as_mut() {
        for text in notes {
            play_state.show_toast(text);
        }
    }
    let thrown = if std::mem::take(&mut view.sim.throw_pending) { react::throw_off(&mut view.sim, &ground) } else { None };
    if thrown.is_some() {
        view.sim.getup_s = get_up_seconds(&view.sim.danger_cfg);
    }
    let damage = throw_damage(&view.sim.danger_cfg);
    view.sim.tick_care(dt, ridden);
    view.sample_scare(wgen, dt);
    if let Some(spot) = thrown {
        throw_rider(actors, spot, damage);
    }
}

/// The flat positions (x, z) of the live zombies: what a hurt horse runs away from.
fn zombie_positions(actors: &ActorsState) -> Vec<[f32; 2]> {
    actors.zombies.as_ref().map_or_else(Vec::new, |zs| {
        zs.list.iter().filter(|z| !z.health.is_dead()).map(|z| [z.position.x, z.position.z]).collect()
    })
}

/// The rider lands at the spot the horse threw them to (R53-07): not riding any more, and takes the
/// throw damage (the get-up timer is set by the caller).
fn throw_rider(actors: &mut ActorsState, spot: Vec3, damage: f32) {
    actors.riding = game::Riding::None;
    actors.player = spot;
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position = spot;
        p.velocity = Vec3::ZERO;
    }
    if let Some(c) = actors.combat.as_mut() {
        c.health.take_damage(DamageInfo::new(damage));
    }
}

/// Places the `--horse=` test pose (once). Only the tame pose starts a scripted run; the other
/// poses are pictures (the player stands there, the prompts show, nothing presses E for them).
fn place_pending(dt: f32, play: &mut PlaySide, actors: &mut ActorsState, world: &WorldState) {
    place_ride_setup(dt, play, actors, world);
    let Some(view) = actors.horses.as_mut() else { return };
    let Some(pose) = view.sim.tame.pending_pose else { return };
    let ground = |x: f32, z: f32| world.height(x, z);
    let (Some(p), Some(play_state)) = (actors.player_ctrl.as_mut(), play.play.as_mut()) else { return };
    let placed = run::place_pose(pose, &mut view.sim, p.position, p.yaw, &mut play_state.inventory, &ground);
    let Some((pos, yaw)) = placed else {
        view.sim.tame.pending_wait += dt;
        if view.sim.tame.pending_wait > POSE_WAIT_S {
            log::warn!("--horse: no real horse found near the pose; giving up");
            view.sim.tame.pending_pose = None;
        }
        return;
    };
    view.sim.tame.pending_pose = None;
    p.position = pos;
    p.yaw = yaw;
    p.velocity = Vec3::ZERO;
    p.crouching = matches!(pose, TestPose::Approach | TestPose::Feed | TestPose::Tame);
    actors.player = pos;
    if pose == TestPose::Scare
        && let Some(wgen) = world.world_gen.as_deref()
    {
        view.start_scare(pos, wgen);
        log::info!("--horse=scare: scripted sprint at the herd, {} horse(s) near", view.sim.tame.scare.as_ref().map_or(0, |r| r.start_ids.len()));
    }
    if pose == TestPose::Tame
        && let Some((id, _)) = nearest_wild(&view.sim, pos, POSE_SEARCH_M)
        && let Some(uid) = view.sim.live_wild(id).map(|h| h.wild_uid)
    {
        let food = run::food_count(&play_state.inventory, &view.sim.config.food_items);
        view.sim.tame.run = Some(TameRun::new(id, uid, food));
        log::info!("--horse=tame: scripted run on wild horse {id} (uid {uid}), food {food}");
    }
}

/// The `--horse=ride` test setup (R52-07a): tames a wild horse beside the player, saddles it from the bag,
/// and sets the player beside it. Does nothing unless the test flag asked for it.
fn place_ride_setup(dt: f32, play: &mut PlaySide, actors: &mut ActorsState, world: &WorldState) {
    let Some(view) = actors.horses.as_mut() else { return };
    if view.ride_pending.is_none() {
        return;
    }
    let Some(at) = actors.player_ctrl.as_ref().map(|p| p.position) else { return };
    let Some(inventory) = play.play.as_mut().map(|ps| &mut ps.inventory) else { return };
    let Some((pos, yaw)) = crate::horse_ride::drive::place_setup(dt, view, at, inventory, world) else { return };
    // A ride picture (R52-07b) rides or mounts at once, with no scripted run
    let solid = view.sim.ride_picture.is_some_and(|p| p.solid);
    crate::horse_ride::drive::finish_picture_setup(view, &mut actors.riding);
    // The solid picture (R52-10): a fence and a tree ahead of the horse, queued for the renderer
    if let Some(t) = view.sim.tamed.as_ref().filter(|_| solid) {
        let ground = |x: f32, z: f32| world.height(x, z);
        for (model, at, scene_yaw) in crate::horse_ride::solid_scene::solid_scenery(t.position, t.yaw, &ground) {
            actors.gunsmith_world.queue_scenery(model, at, scene_yaw);
        }
    }
    if let Some(p) = actors.player_ctrl.as_mut() {
        p.position = pos;
        p.yaw = yaw;
        p.velocity = Vec3::ZERO;
    }
    actors.player = pos;
}
