use super::Ctx;
use super::super::*;

pub(super) fn prepare_actions(
    actions: &Actions,
    session: &mut SessionState,
    downed: bool,
    getting_up: bool,
) -> Actions {
    let mut actions = *actions;
    session.anim_shot.apply_actions(&mut actions, session.autowalk);
    if downed || getting_up {
        actions.sprint = false;
        actions.jump = false;
        actions.crouch = false;
        actions.aim = false;
    }
    actions
}

pub(super) fn update_rig(actors: &mut ActorsState, actions: &Actions, dt: f32) {
    let (Some(p), Some(rig)) = (actors.player_ctrl.as_mut(), actors.camera_rig.as_mut()) else {
        return;
    };
    rig.update(actions, p.crouching, dt);
    p.first_person = rig.is_first_person;
}

/// Boat riding, including the motor boat's zombie list and engine noise.
pub(super) fn step_boat_rider(
    ctx: &mut Ctx,
    actions: &Actions,
    downed: bool,
    getting_up: bool,
    two_handed: bool,
) {
    // V6: a raft or skiff the player rides steers from the move keys and carries the player
    let raft_lake = ctx.world.world_gen.as_ref().and_then(|g| g.lake());
    if crate::rafts::ride::step_raft_rider(ctx.actors, raft_lake, actions.move_vec, ctx.dt) {
        return;
    }
    let rider_in = crate::boat_ride::RiderInput {
        dt: ctx.dt,
        move_x: actions.move_vec.x,
        move_y: actions.move_vec.y,
        busy: ctx.attack || actions.aim || ctx.actors.guard.is_blocking(),
        two_handed,
        interact: ctx.input.pressed(ctx.ui.keys.interact)
            && !ctx.ui.screen_open()
            && !downed
            && !getting_up,
    };
    let lake = ctx.world.world_gen.as_ref().and_then(|g| g.lake());
    let ground = |x: f32, z: f32| {
        ctx.world
            .physics
            .ground_height(x, z)
            .unwrap_or_else(|| ctx.world.height(x, z))
    };
    // The motor boat's driver needs the zombies' positions (they can damage the hull) and pushes
    // its engine noise into the list the zombies hear (the same list the cars use)
    let motor_zombies: Vec<glam::Vec2> =
        if ctx.actors.riding.boat_id() == Some(game::boats::MOTOR_BOAT_ID) {
            ctx.actors.zombies.as_ref().map_or_else(Vec::new, |z| {
                crate::boat_world::motor_rider::living_zombie_xz(
                    z.list.iter().map(|q| (q.position, q.health.is_dead())),
                )
            })
        } else {
            Vec::new()
        };
    let motor_env = crate::boat_world::motor_rider::MotorEnv {
        zombies: &motor_zombies,
        noise_out: &mut ctx.actors.scream_noises,
    };
    // The river boat (R50-08) has its own rider: its stretch, its surface, its exit
    let river_ride = crate::boat_river_ride::is_river_ride(&ctx.actors.riding);
    let rider_ev = match ctx.actors.player_ctrl.as_mut() {
        Some(pl) if river_ride => match (ctx.world.world_gen.as_ref(), ctx.actors.boats.as_mut()) {
            (Some(wgen), Some(bw)) => crate::boat_river_ride::frame_river_rider(
                &rider_in,
                wgen,
                &ground,
                bw,
                &mut ctx.actors.riding,
                pl,
            ),
            _ => crate::boat_ride::RiderEvent::NotRiding,
        },
        Some(pl) => crate::boat_ride::frame_rider(
            &rider_in,
            lake,
            &ground,
            ctx.actors.boats.as_mut(),
            &mut ctx.actors.riding,
            pl,
            motor_env,
        ),
        None => crate::boat_ride::RiderEvent::NotRiding,
    };
    if rider_ev == crate::boat_ride::RiderEvent::GotOut {
        ctx.ui.e_used = true;
    }
}

/// Mount and dismount timers, the ridden horse and the rider's seat. Returns the phase from before.
pub(super) fn step_horse(ctx: &mut Ctx) -> crate::horse_ride::RidePhase {
    let horse_phase = ctx
        .actors
        .horses
        .as_ref()
        .map_or(Default::default(), |v| v.sim.ride_phase);
    if let Some(pl) = ctx.actors.player_ctrl.as_mut() {
        crate::horse_ride::step_frame(
            ctx.dt,
            ctx.input,
            &ctx.ui.keys.movement,
            &*ctx.world,
            ctx.actors.horses.as_mut(),
            &mut ctx.actors.riding,
            pl,
        );
    }
    horse_phase
}

/// Ladders and grabbing first, then normal walking. Returns whether the player is climbing.
pub(super) fn step_movement(
    ctx: &mut Ctx,
    actions: &Actions,
    downed: bool,
    in_car: bool,
    in_boat: bool,
    horse_busy: bool,
    getting_up: bool,
) -> bool {
    let mut grab = ctx.input.pressed(ctx.ui.keys.interact)
        && !ctx.ui.screen_open()
        && !ctx.dead
        && !downed;
    apply_test_teleports(ctx.world, ctx.actors, ctx.session, &mut grab);
    step_locomotion(
        ctx.dt,
        actions,
        grab,
        ctx.dead,
        downed,
        in_car || in_boat || horse_busy || getting_up,
        ctx.world,
        ctx.actors,
        ctx.play,
        ctx.ui,
    )
}

