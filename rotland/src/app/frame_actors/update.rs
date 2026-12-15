//! The phases of one actor frame: downed state, vehicle exits, then the playing update.

use super::*;

mod combat;
mod rides;

use combat::{step_combat, step_guard_and_weapons};
use rides::{prepare_actions, step_boat_rider, step_horse, step_movement, update_rig};

/// Everything one actor phase may touch, gathered once per frame.
pub(super) struct Ctx<'a> {
    pub input: &'a Input,
    pub dt: f32,
    pub actions: &'a Actions,
    pub attack: bool,
    pub dead: bool,
    pub render: &'a mut RenderState,
    pub world: &'a mut WorldState,
    pub actors: &'a mut ActorsState,
    pub play: &'a mut PlaySide,
    pub ui: &'a mut UiState,
    pub session: &'a mut SessionState,
    pub audio: &'a mut Option<audio::Audio>,
}

pub(super) fn step_frame(ctx: &mut Ctx) {
    let downed = step_downed(ctx);
    step_incapacitated_vehicles(ctx, downed);
    step_playing(ctx, downed);
}

/// Updates the downed state and the scripted explosion test, returning whether the player is down.
fn step_downed(ctx: &mut Ctx) -> bool {
    let downed = ctx.actors.downed.is_down();
    let self_revive_held = downed
        && ctx.input.held(ctx.ui.keys.interact)
        && !ctx.ui.screen_open()
        && !ctx.ui.menus.as_ref().is_some_and(|m| m.is_open());
    ctx.actors
        .downed
        .set_frame_input(self_revive_held, ctx.session.play_time);
    crate::downed_play::sync_downed_visual(
        &mut ctx.actors.downed,
        ctx.render,
        ctx.play,
        ctx.actors.combat.as_mut(),
        ctx.actors.player_visual.as_mut(),
        ctx.session.anim_shot.is_pose_frozen(),
    );
    if ctx.session.test_explosion && ctx.session.time > 0.05 {
        ctx.session.test_explosion = false;
        let forward = game::yaw_forward(
            ctx.actors.player_ctrl.as_ref().map_or(0.0, |p| p.yaw),
        );
        let pos = ctx.actors.player + forward * 5.0 + Vec3::Y * 0.5;
        crate::explosion_view::ExplosionView::spawn(&mut ctx.render.explosion_view, pos, 6.0);
    }
    downed
}

/// Death or knockdown while driving must park the car and restore the on-foot camera.
fn step_incapacitated_vehicles(ctx: &mut Ctx, downed: bool) {
    if !ctx.dead && !downed {
        return;
    }
    if let Some(cars) = ctx.actors.cars.as_mut()
        && let Some(id) = ctx.actors.riding.car_id().map(str::to_string)
    {
        let spot = cars.exit(&id, &ctx.world.physics);
        ctx.actors.riding = game::Riding::None;
        if let Some(p) = ctx.actors.player_ctrl.as_mut() {
            p.position = spot + Vec3::Y * 0.1;
            p.velocity = Vec3::ZERO;
        }
    }
    // V1: the same for a motorbike
    crate::bike_play::eject_if_incapacitated(ctx.actors, ctx.world);
    // V10 RD: a downed rider is dropped off the raft (it stays where it is).
    if ctx.actors.riding.raft_id().is_some() {
        ctx.actors.riding = game::Riding::None;
    }
    if ctx.actors.riding.boat_id().is_some() {
        // The trip test ends with the rower's death, so nobody is seated again the next frame
        if let Some(bw) = ctx.actors.boats.as_mut() {
            bw.trip = false;
        }
        let lake = ctx.world.world_gen.as_ref().and_then(|g| g.lake());
        let ground = |x: f32, z: f32| {
            ctx.world
                .physics
                .ground_height(x, z)
                .unwrap_or_else(|| ctx.world.height(x, z))
        };
        let river_gen = ctx
            .world
            .world_gen
            .as_ref()
            .filter(|_| crate::boat_river_ride::is_river_ride(&ctx.actors.riding));
        if let (Some(p), Some(wgen)) = (ctx.actors.player_ctrl.as_mut(), river_gen) {
            let bw = ctx.actors.boats.as_ref();
            if let Some(bw) = bw {
                crate::boat_river_ride::eject_river(
                    wgen,
                    &ground,
                    bw,
                    &mut ctx.actors.riding,
                    p,
                );
            }
        } else if let Some(p) = ctx.actors.player_ctrl.as_mut() {
            crate::boat_ride::eject(
                lake,
                &ground,
                ctx.actors.boats.as_ref(),
                &mut ctx.actors.riding,
                p,
            );
        }
    }
    ctx.actors.car_camera.deactivate();
    ctx.actors.car_input = game::CarInput::default();
    // R101: death or knockdown gets the rider off the train (the train keeps running).
    if ctx.actors.riding.train_id().is_some() {
        ctx.actors.riding = game::Riding::None;
        if let Some(t) = ctx.actors.train.as_mut() {
            t.state.disembark();
        }
    }
    if let Some(a) = ctx.audio.as_mut() {
        a.set_car_engine(false, 0.0);
    }
}

/// The on-foot update, entered only when both the player and camera rig exist.
fn step_playing(ctx: &mut Ctx, downed: bool) {
    if ctx.actors.player_ctrl.is_none() || ctx.actors.camera_rig.is_none() {
        return;
    }
    // Thrown from the horse and getting up (R53-08): no move, no aim, no attack, no interact
    let getting_up = ctx.actors.horses.as_ref().is_some_and(|v| v.sim.getup_s > 0.0);
    let actions = prepare_actions(ctx.actions, ctx.session, downed, getting_up);
    update_rig(ctx.actors, &actions, ctx.dt);
    let hit_paused = ctx.actors.hit_pause.tick(ctx.dt);

    drive_or_exit_car(
        ctx.input,
        ctx.dt,
        &actions,
        ctx.world,
        ctx.actors,
        ctx.play,
        ctx.ui,
        ctx.session,
        ctx.audio,
    );
    crate::bike_play::drive_or_exit_bike(
        ctx.input,
        ctx.dt,
        &actions,
        ctx.world,
        ctx.actors,
        ctx.play,
        ctx.ui,
        ctx.session,
        ctx.audio,
    );
    let two_handed = ctx
        .actors
        .combat
        .as_ref()
        .and_then(|c| c.weapon_def())
        .is_some_and(|w| w.two_handed);
    step_boat_rider(ctx, &actions, downed, getting_up, two_handed);
    crate::train_play::step_frame(
        ctx.dt,
        ctx.input,
        ctx.ui.keys.interact,
        ctx.world,
        ctx.actors,
        ctx.play,
    );
    // V5: the rail handcar (runs after the train so the train's distance is current)
    crate::handcar::step_frame(ctx.dt, ctx.input, ctx.ui.keys.interact, ctx.world, ctx.actors, ctx.play);
    let horse_phase = step_horse(ctx);

    let in_car = ctx.actors.riding.car_id().is_some();
    let in_bike = ctx.actors.riding.bike_id().is_some();
    // V10 RD: a raft carries the player like a boat does (no walking while aboard).
    let in_boat = ctx.actors.riding.boat_id().is_some() || ctx.actors.riding.raft_id().is_some();
    // R101: riding the train locks walking like a boat does, but shooting stays free.
    let in_train = ctx.actors.riding.train_id().is_some();
    // On the horse or climbing on or off it: no walking, no weapons (R52-07a)
    let horse_busy = crate::horse_ride::is_busy(&ctx.actors.riding, horse_phase);
    let climbing = step_movement(
        ctx, &actions, downed, in_car || in_bike, in_boat || in_train, horse_busy, getting_up,
    );
    step_combat(
        ctx,
        downed,
        getting_up,
        horse_phase,
        hit_paused,
        two_handed,
    );
    step_guard_and_weapons(ctx, downed, in_car || in_bike, horse_busy, climbing);
}

