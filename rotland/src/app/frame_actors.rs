//! Actor movement, camera rig, melee combat, and tree felling.

use engine::Input;
use game::Actions;
use glam::Vec3;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

use super::frame_actors_combat::{
    step_guard, step_melee_and_respawn, step_ranged_and_projectiles,
};
use super::frame_actors_move::{
    apply_test_teleports, drive_or_exit_car, step_locomotion, update_camera_and_aim,
};
use super::save_load::save_now;
use super::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::bench;

/// Third-person camera like Godot's CameraRig: 4 m spring arm, 0.55 m right shoulder, looking slightly down.
pub fn camera_follow(camera: &mut engine::render::Camera, player: Vec3, yaw: f32) {
    camera.yaw = yaw;
    camera.pitch = -0.25;
    let f = camera.forward();
    let right = f.cross(Vec3::Y).normalize_or_zero();
    let pivot = player + Vec3::new(0.0, 1.6, 0.0) + right * 0.55 + Vec3::Y * 0.2;
    camera.position = pivot - f * 4.0;
}

// TODO(R11): move to game/ with tests
pub fn strike_trees(
    swung: Option<(game::WeaponDef, Vec3)>,
    player_pos: Vec3,
    world: &mut WorldState,
    play: &mut PlaySide,
    audio: &mut Option<audio::Audio>,
) {
    // An axe swing that lands near a tree chops it (Godot MeleeHandler + TreeStrike/TreeFelling)
    if let Some((weapon, dir)) = swung
        && weapon.tags.iter().any(|t| t == "chop")
        && let Some(st) = world.streamer.as_mut()
    {
        let me = player_pos;
        let hit = {
            let near = st.chunks.iter().flat_map(|(c, ch)| {
                ch.trees
                    .iter()
                    .filter(move |t| t.position.distance_squared(me) < 36.0)
                    .map(move |t| game::TreeCandidate::new(*c, t.index, t.position, &t.model))
            });
            game::find_tree_strike(me + Vec3::Y, dir, weapon.range, weapon.arc_deg, near)
        };
        if let Some(hit) = hit {
            if let Some(play_state) = play.play.as_mut() {
                play_state.apply_equipped_hit_wear();
            }
            let id = game::tree_id(hit.chunk, hit.index);
            let model = st
                .chunks
                .get(&hit.chunk)
                .and_then(|ch| ch.trees.iter().find(|t| t.index == hit.index))
                .map(|t| t.model.clone())
                .unwrap_or_default();
            let r = world.trees.strike(&id, hit.point, &model, Some(&weapon.id), None, me);
            if let (Some(sound), Some(a)) = (r.sound_event, audio.as_mut()) {
                a.play_at(sound, hit.point);
            }
            if r.felled {
                if let Some(slot) = st.fell(&mut world.physics, hit.chunk, hit.index) {
                    world.falling.insert(id, (hit.chunk, slot));
                }
                // The wood lands 1.5 m to the +X side, on the ground (Godot TreeFelling.Fell)
                if r.wood_given > 0 && let Some(play_state) = play.play.as_mut() {
                    let (x, z) = (hit.point.x + 1.5, hit.point.z);
                    let y = world.physics.ground_height(x, z).unwrap_or(hit.point.y) + 0.125;
                    play_state.drop_on_ground("wood", r.wood_given, Vec3::new(x, y, z));
                    play_state.show_toast(format!("Tree felled: +{} wood", r.wood_given));
                }
            }
        }
    }
}

/// Updates player locomotion, camera rigs, ladders, vehicle ride positions, and combat swings.
pub fn update_actors(
    input: &Input,
    dt: f32,
    actions: &Actions,
    attack: bool,
    dead: bool,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &mut SessionState,
    audio: &mut Option<audio::Audio>,
) {
    let _phase = engine::timing::PhaseScope::new("zombies/actors");
    let downed = actors.downed.is_down();
    let self_revive_held = downed
        && input.held(ui.keys.interact)
        && !ui.screen_open()
        && !ui.menus.as_ref().is_some_and(|m| m.is_open());
    actors.downed.set_frame_input(self_revive_held, session.play_time);
    crate::downed_play::sync_downed_visual(
        &mut actors.downed,
        render,
        play,
        actors.combat.as_mut(),
        actors.player_visual.as_mut(),
        session.anim_shot.is_pose_frozen(),
    );
    if session.test_explosion && session.time > 0.05 {
        session.test_explosion = false;
        let forward = game::yaw_forward(
            actors.player_ctrl.as_ref().map_or(0.0, |p| p.yaw),
        );
        let pos = actors.player + forward * 5.0 + Vec3::Y * 0.5;
        crate::explosion_view::ExplosionView::spawn(&mut render.explosion_view, pos, 6.0);
    }
    // Death or knockdown while driving must park the car and restore the on-foot camera.
    if dead || downed {
        if let Some(cars) = actors.cars.as_mut()
            && let Some(id) = actors.riding.car_id().map(str::to_string)
        {
            let spot = cars.exit(&id, &world.physics);
            actors.riding = game::Riding::None;
            if let Some(p) = actors.player_ctrl.as_mut() {
                p.position = spot + Vec3::Y * 0.1;
                p.velocity = Vec3::ZERO;
            }
        }
        if actors.riding.boat_id().is_some() {
            // The trip test ends with the rower's death, so nobody is seated again the next frame
            if let Some(bw) = actors.boats.as_mut() {
                bw.trip = false;
            }
            let lake = world.world_gen.as_ref().and_then(|g| g.lake());
            let ground = |x: f32, z: f32| {
                world
                    .physics
                    .ground_height(x, z)
                    .unwrap_or_else(|| world.height(x, z))
            };
            let river_gen = world.world_gen.as_ref().filter(|_| crate::boat_river_ride::is_river_ride(&actors.riding));
            if let (Some(p), Some(wgen)) = (actors.player_ctrl.as_mut(), river_gen) {
                let bw = actors.boats.as_ref();
                if let Some(bw) = bw {
                    crate::boat_river_ride::eject_river(wgen, &ground, bw, &mut actors.riding, p);
                }
            } else if let Some(p) = actors.player_ctrl.as_mut() {
                crate::boat_ride::eject(lake, &ground, actors.boats.as_ref(), &mut actors.riding, p);
            }
        }
        actors.car_camera.deactivate();
        actors.car_input = game::CarInput::default();
        if let Some(a) = audio.as_mut() {
            a.set_car_engine(false, 0.0);
        }
    }
    if let (Some(p), Some(rig)) = (actors.player_ctrl.as_mut(), actors.camera_rig.as_mut()) {
        let mut actions = *actions;
        session.anim_shot.apply_actions(&mut actions, session.autowalk);
        // Thrown from the horse and getting up (R53-08): no move, no aim, no attack, no interact
        let getting_up = actors.horses.as_ref().is_some_and(|v| v.sim.getup_s > 0.0);
        if downed || getting_up {
            actions.sprint = false;
            actions.jump = false;
            actions.crouch = false;
            actions.aim = false;
        }
        let actions = &actions;
        rig.update(actions, p.crouching, dt);
        p.first_person = rig.is_first_person;
        let hit_paused = actors.hit_pause.tick(dt);

        drive_or_exit_car(input, dt, actions, world, actors, play, ui, session, audio);
        let two_handed = actors
            .combat
            .as_ref()
            .and_then(|c| c.weapon_def())
            .is_some_and(|w| w.two_handed);
        let rider_in = crate::boat_ride::RiderInput {
            dt,
            move_x: actions.move_vec.x,
            move_y: actions.move_vec.y,
            busy: attack || actions.aim || actors.guard.is_blocking(),
            two_handed,
            interact: input.pressed(ui.keys.interact) && !ui.screen_open() && !downed && !getting_up,
        };
        let lake = world.world_gen.as_ref().and_then(|g| g.lake());
        let ground = |x: f32, z: f32| {
            world
                .physics
                .ground_height(x, z)
                .unwrap_or_else(|| world.height(x, z))
        };
        // The motor boat's driver needs the zombies' positions (they can damage the hull) and pushes
        // its engine noise into the list the zombies hear (the same list the cars use)
        let motor_zombies: Vec<glam::Vec2> = if actors.riding.boat_id() == Some(game::boats::MOTOR_BOAT_ID) {
            actors.zombies.as_ref().map_or_else(Vec::new, |z| {
                crate::boat_world::motor_rider::living_zombie_xz(
                    z.list.iter().map(|q| (q.position, q.health.is_dead())),
                )
            })
        } else {
            Vec::new()
        };
        let motor_env = crate::boat_world::motor_rider::MotorEnv {
            zombies: &motor_zombies,
            noise_out: &mut actors.scream_noises,
        };
        // The river boat (R50-08) has its own rider: its stretch, its surface, its exit
        let river_ride = crate::boat_river_ride::is_river_ride(&actors.riding);
        let rider_ev = match actors.player_ctrl.as_mut() {
            Some(pl) if river_ride => match (world.world_gen.as_ref(), actors.boats.as_mut()) {
                (Some(wgen), Some(bw)) => crate::boat_river_ride::frame_river_rider(
                    &rider_in,
                    wgen,
                    &ground,
                    bw,
                    &mut actors.riding,
                    pl,
                ),
                _ => crate::boat_ride::RiderEvent::NotRiding,
            },
            Some(pl) => crate::boat_ride::frame_rider(
                &rider_in,
                lake,
                &ground,
                actors.boats.as_mut(),
                &mut actors.riding,
                pl,
                motor_env,
            ),
            None => crate::boat_ride::RiderEvent::NotRiding,
        };
        if rider_ev == crate::boat_ride::RiderEvent::GotOut {
            ui.e_used = true;
        }
        // The owner's horse (R52-07a): mount and dismount timers, the ridden horse and the rider's seat
        let horse_phase = actors.horses.as_ref().map_or(Default::default(), |v| v.sim.ride_phase);
        if let Some(pl) = actors.player_ctrl.as_mut() {
            crate::horse_ride::step_frame(
                dt,
                input,
                &ui.keys.movement,
                &*world,
                actors.horses.as_mut(),
                &mut actors.riding,
                pl,
            );
        }
        let in_car = actors.riding.car_id().is_some();
        let in_boat = actors.riding.boat_id().is_some();
        // On the horse or climbing on or off it: no walking, no weapons (R52-07a)
        let horse_busy = crate::horse_ride::is_busy(&actors.riding, horse_phase);
        // Ladders first: while climbing, the ladder moves the player instead of walking
        let mut grab = input.pressed(ui.keys.interact)
            && !ui.screen_open()
            && !dead
            && !downed;
        apply_test_teleports(world, actors, session, &mut grab);
        let climbing = step_locomotion(
            dt, actions, grab, dead, downed, in_car || in_boat || horse_busy || getting_up, world, actors, play, ui,
        );
        let is_grenade = actors
            .combat
            .as_ref()
            .and_then(|c| c.weapon_def())
            .is_some_and(|w| w.id == "grenade");
        // A two-handed weapon needs both hands: no swing from the boat (R49-06b)
        // From the saddle (R53-08): a two-handed weapon is refused with its notice, once per press (guns: gun.rs)
        let weapon_def = actors.combat.as_ref().and_then(|c| c.weapon_def());
        let saddle = crate::horse_ride::weapon::saddle_notice(actors.riding.horse_id().is_some(), weapon_def);
        if let (true, Some(text), Some(pl)) = (attack, saddle.as_ref(), play.play.as_mut())
            && weapon_def.is_some_and(|w| w.kind != game::WeaponKind::Gun)
        {
            pl.show_toast(text.clone());
        }
        let swing_blocked = crate::boat_ride::weapon_blocks_in_boat(&actors.riding, two_handed)
            || saddle.is_some()
            || horse_phase.is_busy()
            || getting_up;
        let swung = step_melee_and_respawn(
            dt,
            hit_paused,
            attack && !is_grenade && !swing_blocked,
            downed,
            world,
            actors,
            play,
            audio,
        );
        let player_pos = actors
            .player_ctrl
            .as_ref()
            .map_or(actors.player, |pl| pl.position);
        // Tree felling helper
        strike_trees(swung, player_pos, world, play, audio);

        let captured = ui.cursor_captured && !ui.screen_open();
        let right_pressed = captured && input.mouse_pressed(MouseButton::Right);
        let reload_pressed = !in_car && captured && input.pressed(ui.keys.reload);
        step_guard(
            input, dt, dead, downed, in_car || horse_busy, climbing, captured, actors, play, session,
        );
        step_ranged_and_projectiles(
            input,
            dt,
            dead,
            downed,
            in_car || horse_busy,
            captured,
            right_pressed,
            reload_pressed,
            render,
            world,
            actors,
            play,
            audio,
        );
        let mut grenades = std::mem::take(&mut actors.grenades);
        grenades.update(
            input, dt, dead, downed, in_car || horse_busy, captured, render, world, actors, play, audio,
        );
        actors.grenades = grenades;
        update_camera_and_aim(input, dt, downed, render, world, actors, play, ui, session);
    }
}

/// Fallback update for the scripted benchmark walk or free camera mode.
pub fn update_walk_or_free(
    input: &Input,
    dt: f32,
    render: &mut RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
    session: &mut SessionState,
) {
    let _phase = engine::timing::PhaseScope::new("zombies/actors");
    if session.walk {
        session.walk_time += dt;
        let yaw = bench::yaw_at(session.walk_time);
        let forward = game::yaw_forward(yaw);
        actors.player += forward * bench::WALK_SPEED * dt;
        actors.player.y = world.height(actors.player.x, actors.player.z);
        camera_follow(&mut render.camera, actors.player, yaw);
    } else {
        render.camera.yaw -= input.mouse_delta.0 * 0.003;
        render.camera.pitch = (render.camera.pitch - input.mouse_delta.1 * 0.003).clamp(-1.5, 1.5);
        let f = render.camera.forward();
        let right = f.cross(Vec3::Y).normalize_or_zero();
        for (key, dir) in [
            (KeyCode::KeyW, f),
            (KeyCode::KeyS, -f),
            (KeyCode::KeyD, right),
            (KeyCode::KeyA, -right),
        ] {
            if input.held(key) {
                render.camera.position += dir * 20.0 * dt;
            }
        }
        actors.player = render.camera.position;
    }
}

/// Checks scripted test timers (`die_at`, `save_at`, and `test_flags`).
pub fn check_scripted_timers(
    session: &mut SessionState,
    render: &mut RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    audio: &mut super::state::AudioState,
) {
    if let (Some(t), Some(c)) = (session.die_at, actors.combat.as_mut())
        && session.time >= t
    {
        session.die_at = None;
        if c.kill() {
            actors.downed.reset();
            if let Some(pv) = actors.player_visual.as_mut() {
                pv.animator.play_die();
            }
        }
    }
    super::test_flags::tick_timers(session, render, world, actors, play, audio);
    if let Some(t) = session.save_at
        && session.time >= t
    {
        session.save_at = None;
        save_now(session, world, actors, play);
        engine::timing::count_save_written();
    }
    // A rest at the safe house bed saves the game (R44-05)
    if std::mem::take(&mut play.safe_house.pending_save) {
        save_now(session, world, actors, play);
    }
}
