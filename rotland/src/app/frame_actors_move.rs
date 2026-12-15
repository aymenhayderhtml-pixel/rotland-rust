//! Vehicle driving, test teleports, locomotion (climb/vault/walk), and camera/aim sync.

use engine::Input;
use glam::Vec3;
use winit::event::MouseButton;

use super::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::display;
use crate::shooting;

/// Handles vehicle exit, driving inputs, and car camera orbit/mode switching.
pub(super) fn drive_or_exit_car(
    input: &Input,
    dt: f32,
    actions: &game::Actions,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
    audio: &mut Option<audio::Audio>,
) {
    let (Some(p), Some(rig)) = (actors.player_ctrl.as_mut(), actors.camera_rig.as_mut()) else {
        return;
    };
    // In a car: the keys drive it, E gets out, the player rides in the driver's seat
    actors.car_input = game::CarInput::default();
    ui.e_used = false;
    let driven = actors.riding.car_id().map(str::to_string);
    if let (Some(id), Some(cars)) = (driven, actors.cars.as_mut()) {
        use winit::keyboard::KeyCode as K;
        let mut exited = false;
        if input.pressed(ui.keys.interact) && ui.hub.is_none() && ui.camp_ui.is_none() {
            // The car must be slow (or flipped) before the driver can climb out
            let can_exit = cars.get(&id).is_some_and(|car| {
                car.speed_kmh() <= cars.config.exit_max_kmh || car.body.is_flipped()
            });
            if can_exit {
                let spot = cars.exit(&id, &world.physics);
                actors.riding = game::Riding::None;
                p.position = spot + Vec3::Y * 0.1;
                p.velocity = Vec3::ZERO;
                ui.e_used = true;
                exited = true;
                actors.car_camera.deactivate();
                if let Some(a) = audio.as_mut() {
                    a.play_at("car_door", spot);
                }
            } else if let Some(play_state) = play.play.as_mut() {
                play_state.show_toast("Slow down to exit".into());
                ui.e_used = true;
            }
        }
        if !exited
            && let Some(car) = cars.get(&id)
        {
            actors.car_input = game::CarInput {
                throttle: -actions.move_vec.y,
                steer: actions.move_vec.x,
                handbrake: input.held(K::Space),
                horn: input.held(K::KeyH),
                lights_toggle: input.pressed(K::KeyL),
                flip_recover: input.pressed(K::KeyR),
                ..Default::default()
            };
            let f = car.body.rotation * Vec3::NEG_Z;
            let car_yaw = (-f.x).atan2(-f.z);
            p.position = car.body.position + Vec3::Y * 0.3;
            p.velocity = Vec3::ZERO;
            p.yaw = car_yaw;
            // Activate the car camera the first frame we drive, feed it the mouse, and let V pick the mode
            if !actors.car_camera.is_active() {
                actors.car_camera.activate();
            }
            // look_delta is already zero when the mouse is free or a screen is open (frame_input),
            // except for arrow-key look, which should turn the car camera too
            actors
                .car_camera
                .orbit(glam::Vec2::new(actions.look_delta.0, actions.look_delta.1));
            if let Some(yaw) = session.test_car_yaw {
                actors.car_camera.set_orbit_yaw(yaw);
            }
            if input.pressed(K::KeyV) && ui.hub.is_none() && ui.camp_ui.is_none() {
                let mode = actors.car_camera.cycle_mode();
                if let Some(play_state) = play.play.as_mut() {
                    play_state.show_toast(format!("Camera: {}", mode.label()));
                }
            }
            // The camera swings back behind the car unless the mouse turns it
            if actions.look_delta.0.abs() < 0.01 {
                let diff = (car_yaw - rig.yaw + std::f32::consts::PI)
                    .rem_euclid(std::f32::consts::TAU)
                    - std::f32::consts::PI;
                rig.yaw += diff * (dt * 2.5).min(1.0);
            }
            ui.e_used = input.pressed(ui.keys.interact) || ui.e_used;
        }
    }
}

/// Applies one-shot `--test-poi`, `--test-chop`, and `--test-climb` teleports.
pub(super) fn apply_test_teleports(
    world: &WorldState,
    actors: &mut ActorsState,
    session: &mut SessionState,
    grab: &mut bool,
) {
    let (Some(p), Some(rig)) = (actors.player_ctrl.as_mut(), actors.camera_rig.as_mut()) else {
        return;
    };
    if session.test_poi && session.time > 1.0 {
        session.test_poi = false;
        let me = p.position;
        let nearest = world.streamer.as_ref().and_then(|s| {
            s.chunks
                .values()
                .flat_map(|c| c.pois.iter())
                .min_by(|a, b| a.position.distance(me).total_cmp(&b.position.distance(me)))
                .map(|q| q.position)
        });
        if let Some(poi) = nearest {
            let away = Vec3::new(me.x - poi.x, 0.0, me.z - poi.z).normalize_or(Vec3::X);
            let at = poi + away * 20.0;
            p.position = Vec3::new(
                at.x,
                world.physics.ground_height(at.x, at.z).unwrap_or(at.y) + 0.05,
                at.z,
            );
            p.yaw = away.x.atan2(away.z);
            rig.yaw = p.yaw;
        }
    }
    if session.test_chop && session.time > 1.0 {
        session.test_chop = false;
        let me = p.position;
        let nearest = world.streamer.as_ref().and_then(|s| {
            s.chunks
                .values()
                .flat_map(|c| c.trees.iter())
                .min_by(|a, b| a.position.distance(me).total_cmp(&b.position.distance(me)))
                .map(|t| t.position)
        });
        if let Some(tree) = nearest {
            let away = Vec3::new(me.x - tree.x, 0.0, me.z - tree.z).normalize_or(Vec3::X);
            let at = tree + away * 1.3;
            p.position = Vec3::new(
                at.x,
                world.physics.ground_height(at.x, at.z).unwrap_or(at.y) + 0.05,
                at.z,
            );
            p.yaw = away.x.atan2(away.z);
            rig.yaw = p.yaw;
        }
    }
    if session.test_climb && session.time > 1.0 {
        session.test_climb = false;
        let nearest = world.streamer.as_ref().and_then(|s| {
            s.ladders
                .iter()
                .min_by(|a, b| a.foot.distance(p.position).total_cmp(&b.foot.distance(p.position)))
                .cloned()
        });
        if let Some(rail) = nearest {
            p.position = rail.foot_interaction_point();
            *grab = true;
        }
    }
}

/// Steps ladder climbing, vaulting, ground walking, and one-shot body animation cues.
/// Returns `true` if the player is actively climbing a ladder this frame.
pub(super) fn step_locomotion(
    dt: f32,
    actions: &game::Actions,
    grab: bool,
    dead: bool,
    downed: bool,
    in_car: bool,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
) -> bool {
    let (Some(p), Some(rig)) = (actors.player_ctrl.as_mut(), actors.camera_rig.as_mut()) else {
        return false;
    };
    let empty_rails = [];
    let rails: &[game::LadderRail] = if grab || actors.climb.is_active() {
        world
            .streamer
            .as_ref()
            .map(|s| s.ladders.as_slice())
            .unwrap_or(&empty_rails)
    } else {
        &empty_rails
    };
    let was_climbing = actors.climb.is_active();
    let climb_in = game::ClimbInput::new(-actions.move_vec.y, actions.jump, grab);
    let climbing = !dead
        && !downed
        && !in_car
        && game::climb_tick(&mut actors.climb, p, &climb_in, rails, dt);
    ui.e_used = ui.e_used || (grab && (climbing || was_climbing));
    static VAULT_CFG: std::sync::OnceLock<game::VaultConfig> = std::sync::OnceLock::new();
    static MANTLE_CFG: std::sync::OnceLock<game::MantleConfig> = std::sync::OnceLock::new();
    let vault_cfg = VAULT_CFG.get_or_init(|| game::VaultConfig::from_repo().unwrap_or_default());
    let mantle_cfg = MANTLE_CFG.get_or_init(|| game::MantleConfig::from_repo().unwrap_or_default());
    if dead || downed || in_car || climbing || actors.riding != game::Riding::None {
        actors.vault.cancel();
        actors.mantle.cancel();
        actors.slide.cancel();
    }
    if in_car {
        // the car moves the player (above)
    } else if climbing {
        rig.yaw = p.yaw;
    } else if actors.vault.is_active() {
        actors.vault.step(p, dt);
    } else if actors.mantle.is_active() {
        actors.mantle.step(p, dt);
    } else if let Some(clip) = (!dead && !downed && actions.jump)
        .then(|| actors.vault.try_start(p, &world.physics, -actions.move_vec.y, vault_cfg))
        .flatten()
    {
        if let Some(pv) = actors.player_visual.as_mut() {
            // HELPER: no config() accessor on HumanoidAnimator; use FullBodyOptions::default() (AnimConfig defaults) and only force hold_last off.
            let opts = humanoid::FullBodyOptions {
                hold_last: false,
                ..humanoid::FullBodyOptions::default()
            };
            pv.animator.play_full_body(clip, opts);
        }
    } else if let Some(clip) = (!dead && !downed && actors.riding.is_none())
        .then(|| actors.mantle.try_start(p, &world.physics, -actions.move_vec.y, mantle_cfg))
        .flatten()
    {
        if let Some(pv) = actors.player_visual.as_mut() {
            let opts = humanoid::FullBodyOptions {
                hold_last: false,
                ..humanoid::FullBodyOptions::default()
            };
            pv.animator.play_full_body(clip, opts);
        }
        if let Some(ps) = play.play.as_mut() {
            ps.camp.skills.add_xp("agility", mantle_cfg.mantle_xp);
        }
    } else {
        let saved_speed_mul = p.speed_multiplier;
        let saved_sprint_cost = p.stamina.sprint_cost_per_sec;
        // V10 W5 V4: pulling the hand cart is a slower walk, never a sprint.
        if let Some(mul) = actors.carts.as_ref().and_then(|c| c.walk_mul()) {
            p.speed_multiplier *= mul;
            p.can_sprint = false;
        }
        if downed {
            p.speed_multiplier *= actors.downed.crawl_speed_mul();
        }
        if let Some(ps) = play.play.as_ref() {
            p.stamina.max = game::Stamina::default().max * (1.0 + ps.camp.skills.get_bonus("staminaMax"));
        }
        if let (Some(ps), true) = (play.play.as_ref(), actors.riding.is_none()) {
            // V10 P1 PH: the old heavy-item slow (R61-09) is gone; weight (weight_play) does it.
            p.speed_multiplier *= 1.0 + ps.camp.skills.get_bonus("moveSpeed");
            // A fracture limps until splinted (painkillers hide it for a while).
            p.speed_multiplier *= ps.medical.move_speed_multiplier(&ps.medical_cfg);
            p.speed_multiplier *= crate::profession_play::mods(ps).move_speed_mul();
        }
        // V10 QD: a raised riot shield slows the walk.
        p.speed_multiplier *= crate::app::shield_hold::walk_mul(&actors.shield);
        if let Some(ps) = play.play.as_mut() {
            // V10 S5: bag cap, slower walk and no sprint over the carry limit.
            crate::weight_play::apply(p, ps);
        }
        p.stamina.sprint_cost_per_sec *= crate::blizzard::sprint_cost_mult(play.blizzard.strength());
        if play.play.as_ref().is_some_and(|ps| ps.boosts.free_sprint()) {
            p.stamina.sprint_cost_per_sec = 0.0; // new: DECISIONS 2026-11-27
        }
        let prev_pos = p.position;
        let fall_speed = (-p.velocity.y).max(0.0);
        let was_airborne = !p.on_floor;
        if !dead
            && !downed
            && actors.riding.is_none()
            && actors.slide.try_start(&*p, actions, &mantle_cfg.slide)
            && let Some(ps) = play.play.as_mut()
        {
            ps.camp.skills.add_xp("agility", mantle_cfg.slide.xp);
        }
        if !actions.crouch {
            actors.slide.cancel();
        }
        if let Some(mul) = actors.slide.step(dt, &mantle_cfg.slide) {
            // Sliding: stay low, keep the momentum forward, and fade the boost.
            let mut slide_actions = *actions;
            slide_actions.crouch = true;
            slide_actions.sprint = false;
            if slide_actions.move_vec.length_squared() < 0.01 {
                slide_actions.move_vec = glam::Vec2::new(0.0, -1.0);
            }
            p.speed_multiplier *= mul;
            p.update(&slide_actions, rig.yaw, &world.physics, &actors.mover, dt);
        } else {
            p.update(actions, rig.yaw, &world.physics, &actors.mover, dt);
        }
        p.speed_multiplier = saved_speed_mul;
        p.stamina.sprint_cost_per_sec = saved_sprint_cost;
        // A hard landing can break a bone.
        if was_airborne && p.on_floor && !downed && actors.riding.is_none() && let Some(ps) = play.play.as_mut() {
            let cfg = ps.medical_cfg.clone();
            let events = ps.medical.on_fall(fall_speed, &cfg);
            for event in events {
                ps.show_toast(event.message());
            }
        }
        if !dead
            && !downed
            && p.is_sprinting
            && actors.riding.is_none()
            && let Some(ps) = play.play.as_mut()
        {
            let dist = (p.position.x - prev_pos.x).hypot(p.position.z - prev_pos.z);
            let xp = ps.agility_tracker.add_sprint_distance(dist);
            if xp > 0 {
                ps.camp.skills.add_xp("agility", xp as f32);
            }
        }
        if !dead
            && !downed
            && p.crouching
            && !p.is_sprinting
            && actors.riding.is_none()
            && let Some(ps) = play.play.as_mut()
        {
            let dist = (p.position.x - prev_pos.x).hypot(p.position.z - prev_pos.z);
            let per_xp = ps.camp.skills.perks().xp_rewards().metres_per_stealth_xp;
            let xp = ps.stealth_tracker.add_sneak_distance(dist, per_xp);
            if xp > 0 {
                ps.camp.skills.add_xp("stealth", xp as f32);
            }
        }
    }
    if let Some(cue) = play.play.as_mut().and_then(|ps| ps.anim_cue.take())
        && !downed
        && let Some(pv) = actors.player_visual.as_mut()
    {
        pv.animator.play_cue(cue);
    }
    climbing
}

/// Syncs `actors.player`, camera rig / car camera, FOV, and aiming animation state.
pub(super) fn update_camera_and_aim(
    input: &Input,
    dt: f32,
    downed: bool,
    render: &mut RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &PlaySide,
    ui: &mut UiState,
    session: &SessionState,
) {
    let (Some(p), Some(rig)) = (actors.player_ctrl.as_ref(), actors.camera_rig.as_ref()) else {
        return;
    };
    actors.player = p.position;
    render.camera = if let Some(orbit_yaw) = session.anim_shot.orbit_camera_yaw(p.yaw) {
        let mut cam_rig = rig.clone();
        cam_rig.yaw = orbit_yaw;
        cam_rig.is_first_person = false;
        if let Some(dist) = session.anim_shot.cam_dist {
            cam_rig.current_spring_length = dist;
        }
        cam_rig.camera(&actors.player, &world.physics)
    } else {
        rig.camera(&actors.player, &world.physics)
    };
    // Driving: the multi-mode car camera (Chase / Close / Hood) with speed pullback and shake
    if actors.riding.car_id().is_some()
        && let Some((car_pos, car_rot, car_speed, car_tag)) = actors
            .cars
            .as_ref()
            .and_then(|c| c.driven_car())
            .map(|car| (car.body.position, car.body.rotation, car.speed_kmh(), car.body.self_tag))
    {
        actors.car_camera.set_bike(false);
        let out = actors
            .car_camera
            .step_drive(dt, car_pos, car_rot, car_speed, car_tag, &world.physics);
        render.camera.position = out.eye;
        render.camera.look_at(out.target);
        render.camera.fov_y_deg = out.fov_y_deg;
    }
    // Motorbike: the same chase camera as the car (V1)
    if let Some((bike_pos, bike_rot, bike_speed, bike_tag)) = crate::bike_play::camera_target(actors) {
        actors.car_camera.set_bike(true);
        let out = actors
            .car_camera
            .step_drive(dt, bike_pos, bike_rot, bike_speed, bike_tag, &world.physics);
        render.camera.position = out.eye;
        render.camera.look_at(out.target);
        render.camera.fov_y_deg = out.fov_y_deg;
    }
    // Rowing: a lower chase camera behind the boat (R49-06b)
    let lake = world.world_gen.as_ref().and_then(|g| g.lake());
    if let Some((eye, target)) =
        crate::boat_ride::chase_camera_for(&actors.riding, actors.boats.as_ref(), lake)
    {
        render.camera.position = eye;
        render.camera.look_at(target);
    }
    // Riding the owner's horse: the chase camera behind it (R52-07a)
    if let Some((eye, target)) = actors.horses.as_ref().and_then(|v| crate::horse_ride::chase_camera(&v.sim, &actors.riding)) {
        render.camera.position = eye;
        render.camera.look_at(target);
    }
    // On foot, the R53 horse pictures (danger, hurt, dead): a close camera on the horse (R53-11)
    if crate::app::test_flags::uses_horse_picture_cam(session.test_flags.horse)
        && actors.riding.horse_id().is_none()
        && let Some((pos, yaw)) = actors.horses.as_ref().and_then(|v| v.sim.tamed.as_ref().map(|t| (t.position, t.yaw)))
    {
        let cam = session.test_flags.horse_cam.unwrap_or(crate::app::test_flags::default_horse_picture_cam(session.test_flags.horse));
        let (eye, target) = crate::app::test_flags::horse_picture_camera(pos, yaw, cam);
        render.camera.position = eye;
        render.camera.look_at(target);
    }
    // The player's field of view (Settings) applies on foot; the car camera owns its own FOV
    let driving = actors.riding.car_id().is_some() || actors.riding.bike_id().is_some();
    if let Some(m) = &ui.menus
        && !driving
    {
        render.camera.fov_y_deg = display::apply_fov(render.camera.fov_y_deg, &m.settings);
    }
    // A gun's aim zoom (the rifle scope zooms much further, CameraRig/GunHandler); moot while driving or downed
    let aiming = !driving
        && !downed
        && ((ui.cursor_captured && input.mouse_held(MouseButton::Right)) || session.anim_shot.block);
    ui.right_held = aiming;
    let melee_in_hand = actors
        .combat
        .as_ref()
        .and_then(|c| c.weapon_def())
        .is_some_and(|w| !w.is_gun() && !w.is_bow() && !w.throwable);
    let anim_aiming = if melee_in_hand {
        actors.guard.is_blocking()
    } else {
        aiming
    };
    if session.anim_shot.pose.is_none()
        && !session.anim_shot.is_pose_frozen()
        && let Some(pv) = actors.player_visual.as_mut()
    {
        pv.animator.set_aiming(anim_aiming);
        pv.animator.set_look_pitch(rig.pitch);
    }
    if let (true, Some(gun)) = (aiming, play.play.as_ref().and_then(|pl| pl.gun.as_ref()))
        && let Some(fov) = shooting::aim_fov(gun, rig.is_first_person)
    {
        render.camera.fov_y_deg = fov;
    }
    actors.melee_shake.update(dt, driving, &actors.hit_feel_cfg);
    if !driving {
        let fwd = render.camera.forward();
        let right = fwd.cross(Vec3::Y).normalize_or_zero();
        let up = right.cross(fwd).normalize_or_zero();
        render.camera.position += actors.melee_shake.offset(right, up);
    }
    render.camera.position += render.explosion_view.camera_shake_offset();
}
