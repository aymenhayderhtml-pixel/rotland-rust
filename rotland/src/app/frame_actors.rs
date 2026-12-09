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

mod update;

/// Third-person camera like Godot's CameraRig: 4 m spring arm, 0.55 m right shoulder, looking slightly down.
pub fn camera_follow(camera: &mut engine::render::Camera, player: Vec3, yaw: f32) {
    camera.yaw = yaw;
    camera.pitch = -0.25;
    let f = camera.forward();
    let right = f.cross(Vec3::Y).normalize_or_zero();
    let pivot = player + Vec3::new(0.0, 1.6, 0.0) + right * 0.55 + Vec3::Y * 0.2;
    camera.position = pivot - f * 4.0;
}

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
    let mut ctx = update::Ctx {
        input,
        dt,
        actions,
        attack,
        dead,
        render,
        world,
        actors,
        play,
        ui,
        session,
        audio,
    };
    update::step_frame(&mut ctx);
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
    // A rest at the safe house bed or a claimed safehouse bed saves the game (R44-05, V10 W4 B4)
    let rested = std::mem::take(&mut play.safe_house.pending_save);
    let claimed_rest = play
        .play
        .as_mut()
        .is_some_and(|ps| std::mem::take(&mut ps.claims.pending_save));
    if rested || claimed_rest {
        save_now(session, world, actors, play);
    }
}
