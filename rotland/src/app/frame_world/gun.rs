//! Gun shooting for one frame: fire, reload, bash, the gun's kick, the muzzle flash and the shot sounds.

use engine::Input;
use winit::event::MouseButton;

use super::super::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::{shooting, wildlife};

/// Guns shooting, reload and bash for the living player on foot or in a car.
pub(super) fn gun_block(
    input: &Input,
    dt: f32,
    session: &SessionState,
    render: &mut RenderState,
    ui: &UiState,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    world: &WorldState,
    audio: &mut Option<audio::Audio>,
) {
    // Minimap noise rings age once per frame (R61-10); the zombies' noise is not touched
    actors.noise_rings.tick(dt);
    // R85: holes age, and the campfires feed the particle emitters (lit fires only)
    render.hole_fx.tick(dt);
    let fires = play.play.as_ref().map(|p| p.camp.campfires.campfires()).unwrap_or(&[]);
    render.particle_fx.tick(dt, fires.iter().map(|f| (f.position, f.is_lit())));
    // Ridden motorbike: exhaust smoke from the pipe at the back right (2026-12-16)
    if let Some(bike) = actors.riding.bike_id().and_then(|id| actors.bikes.as_ref()?.get(id)) {
        let fwd = bike.forward();
        let right = game::yaw_right(bike.yaw());
        let pipe = bike.position() - fwd * 0.85 + right * 0.18 + glam::Vec3::Y * 0.35; // new: DECISIONS 2026-12-16 (pipe spot on the bike model, by eye)
        let throttle = actors.car_input.throttle.abs();
        render.particle_fx.spawn_exhaust(dt, pipe, -fwd, throttle);
    }
    if play.play.is_none() || actors.player_ctrl.is_none() {
        return;
    }
    let captured = ui.cursor_captured;
    let in_car = actors.riding.car_id().is_some();
    // A two-handed gun needs both hands: no shot from the boat (R49-06b)
    let two_handed = actors
        .combat
        .as_ref()
        .and_then(|c| c.weapon_def())
        .is_some_and(|w| w.two_handed);
    // On the owner's horse (R53-08): a pistol shoots, a two-handed gun is refused with a notice;
    // no shot while climbing on or off, or while getting up after a throw
    let horse_phase = actors.horses.as_ref().map_or(Default::default(), |v| v.sim.ride_phase);
    let getting_up = actors.horses.as_ref().is_some_and(|v| v.sim.getup_s > 0.0);
    let def = actors.combat.as_ref().and_then(|c| c.weapon_def());
    let saddle = crate::horse_ride::weapon::saddle_notice(actors.riding.horse_id().is_some(), def);
    if let Some(text) = saddle.as_ref()
        && def.is_some_and(|w| w.kind == game::WeaponKind::Gun)
        && ui.cursor_captured
        && input.mouse_pressed(MouseButton::Left)
        && let Some(play_state) = play.play.as_mut()
    {
        play_state.show_toast(text.clone());
    }
    let blocked = crate::boat_ride::weapon_blocks_in_boat(&actors.riding, two_handed)
        || horse_phase.is_busy()
        || getting_up
        || saddle.is_some();
    // V10 C3: X cycles the ammo type when the weapon lists more than one and the bag holds some
    if !in_car
        && captured
        && input.pressed(ui.keys.cycle_ammo)
        && def.is_some_and(|w| w.is_gun())
        && let (Some(play_state), Some(weapon)) = (play.play.as_mut(), def)
    {
        play_state.cycle_ammo(weapon);
    }
    let ammo_index = def.map_or(0, |w| play.play.as_ref().map_or(0, |p| p.ammo_index(w)));
    let shoot = shooting::ShootInput {
        // --autoattack clicks every other frame, so semi-automatic guns see a fresh press each time
        fire_pressed: !blocked
            && ((session.autoattack && ((session.time * 10.0) as u32).is_multiple_of(2))
                || (captured && input.mouse_pressed(MouseButton::Left))),
        fire_held: !blocked && captured && input.mouse_held(MouseButton::Left),
        // R reloads on foot, flip recovery in a car
        reload_pressed: !in_car && input.pressed(ui.keys.reload),
        aiming: !blocked && captured && input.mouse_held(MouseButton::Right),
        ammo_index,
    };
    render.gun_feel.update(dt);
    if let Some(ev) = run_shoot(dt, shoot, play, actors, render, world) {
        let Some(play_state) = play.play.as_mut() else {
            return;
        };
        apply_shot_feedback(&ev, &shoot, play_state, actors, render, audio);
    }
    actors.fp_sway.fp_kick = render.gun_feel.fp_kick();
    if let Some(rig) = actors.camera_rig.as_mut() {
        let (pitch_deg, yaw_deg) = render.gun_feel.view_kick_deg();
        rig.kick_pitch_deg = pitch_deg;
        rig.kick_yaw_deg = yaw_deg;
    }
}

/// Runs one shooting update and applies its stats and gun kick; returns the events.
#[allow(clippy::too_many_arguments)]
fn run_shoot(
    dt: f32,
    shoot: shooting::ShootInput,
    play: &mut PlaySide,
    actors: &mut ActorsState,
    render: &mut RenderState,
    world: &WorldState,
) -> Option<shooting::ShootEvents> {
    let play_state = play.play.as_mut()?;
    let animal_bonus = play_state.camp.skills.get_bonus("animalDamage");
    // Third person: the camera ray finds the point under the crosshair and the shot leaves the gun toward
    // it (shooting::converged_shot), so a zombie close to the player is hit. First person keeps the eye.
    let eye = render.camera.position;
    let forward = render.camera.forward();
    let range = play_state.gun.as_ref().map_or(0.0, |g| g.range);
    let fp = actors.camera_rig.as_ref().is_some_and(|r| r.is_first_person);
    let muzzle = match actors.player_ctrl.as_ref() {
        Some(p) if !fp => p.position + glam::Vec3::Y * 1.35,
        _ => eye,
    };
    let focus = world.physics.raycast(eye, forward, range).map(|h| h.distance);
    let (origin, aim) = shooting::converged_shot(eye, forward, muzzle, focus, range);
    let z = actors.zombies.as_mut()?;
    let ev = play_state.shoot_tick(
        dt,
        shoot,
        origin,
        aim,
        &mut wildlife::Prey {
            zombies: z,
            animals: actors.wildlife.as_mut().map(|w| &mut w.sim),
            animal_bonus,
            horses: actors.horses.as_mut(),
            raiders: play.raiders.as_mut(),
            nests: Some(&mut play.nests),
        },
        &world.physics,
    )?;
    let c = actors.combat.as_mut()?;
    c.kills += ev.kills;
    c.shots += ev.shots_fired;
    if let Some(pv) = actors.player_visual.as_mut() {
        for _ in 0..ev.shots_fired { pv.animator.on_gun_fired(); }
        if ev.reload_started
            && let Some(gun) = play_state.gun.as_ref()
        {
            pv.animator.on_reload_started(gun.reload_time);
        }
    }
    if ev.shots_fired > 0 {
        actors.fp_sway.trigger_shot();
    }
    let active_id = play_state.gun.as_ref().map(|g| g.id.as_str());
    let kick_mult = active_id.map_or(1.0, |id| {
        game::kick_mult(play_state.equipped_mods(), id, &play_state.attachments)
    });
    render.gun_feel.set_kick_mult(kick_mult);
    render.gun_feel.set_context(active_id, shoot.aiming);
    Some(ev)
}

/// Applies a shot's muzzle flash, sounds, noise, bash, impacts and bullet holes.
fn apply_shot_feedback(
    ev: &shooting::ShootEvents,
    shoot: &shooting::ShootInput,
    play_state: &mut crate::play::PlayState,
    actors: &mut ActorsState,
    render: &mut RenderState,
    audio: &mut Option<audio::Audio>,
) {
    let Some(c) = actors.combat.as_mut() else {
        return;
    };
    let Some(p) = actors.player_ctrl.as_mut() else {
        return;
    };
    if let Some(weapon_id) = ev.fired_weapon.as_deref() {
        let fp = actors.camera_rig.as_ref().is_some_and(|r| r.is_first_person);
        let dir = render.camera.forward();
        let muzzle_pos = if fp {
            let right = dir.cross(glam::Vec3::Y).normalize_or_zero();
            let up = right.cross(dir).normalize_or_zero();
            render.camera.position + right * 0.25 - up * 0.14 + dir * 0.72
        } else {
            p.position + glam::Vec3::Y * 1.35 + dir * 0.7
        };
        render.gun_feel.set_muzzle(muzzle_pos, dir);
        for _ in 0..ev.shots_fired {
            render.gun_feel.on_shot(weapon_id);
            render.particle_fx.on_shot(muzzle_pos, dir);
        }
    }
    // No bullets in the gun or the bag: the click swings it as a club (Godot GunBash)
    if ev.bash
        && let Some(gun) = play_state.gun.as_ref()
    {
        c.bash(gun, &mut p.stamina);
    }
    if let Some(a) = audio.as_mut() {
        let at = render.camera.position;
        if ev.shots_fired > 0
            && let Some(sound) = play_state
                .gun
                .as_ref()
                .and_then(|g| a.data.weapon_sound(&g.id, "shot"))
                .map(str::to_string)
        {
            a.play_at(&sound, at);
        }
        if ev.reload_started {
            a.event("reload", Some(at));
        }
        if ev.empty_click || ev.jammed || (ev.broken && shoot.fire_pressed) {
            a.event("dryFire", Some(at));
        }
    }
    // Wild horses hear the gunshot (R51-06b): its centre and radius, for the taming rules
    if ev.shots_fired > 0
        && let (Some(n), Some(h)) = (ev.noise.as_ref(), actors.horses.as_mut())
    {
        h.sim.push_shot(n.position, n.radius);
    }
    // Each gunshot also shows as a minimap ring (R61-10); the Noise pushed below is unchanged
    if let Some(n) = ev.noise.as_ref() {
        actors.noise_rings.push_gun(n.position, n.radius);
    }
    // R85: bullet holes and impact sparks/dust where shots hit the world
    render.hole_fx.push_impacts(&ev.impacts);
    for imp in &ev.impacts {
        render.particle_fx.on_impact(imp.point, imp.normal);
    }
    c.noises.extend(ev.noise);
}
