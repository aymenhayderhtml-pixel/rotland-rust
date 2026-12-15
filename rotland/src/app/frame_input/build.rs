//! Build mode input: slot selection, placing, removing, and doors.

use engine::Input;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

use super::build_mode;
use super::super::state::{ActorsState, PlaySide, RenderState, UiState, WorldState};

/// Build-mode keys and mouse actions for this frame (only while build mode is on).
pub(super) fn handle_build_mode(
    input: &Input,
    render: &RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
) {
    if play.build_mode.active
        && !ui.screen_open()
        && !ui.menus.as_ref().is_some_and(|m| m.is_open())
    {
        select_slot(input, play);
        place_and_remove(input, render, world, actors, play, ui);
    }
}

/// Wheel and digit keys pick the part; R turns it.
fn select_slot(input: &Input, play: &mut PlaySide) {
    if input.wheel > 0.0 {
        play.build_mode.cycle_next();
    } else if input.wheel < 0.0 {
        play.build_mode.cycle_prev();
    }
    for (idx, key) in [
        KeyCode::Digit1,
        KeyCode::Digit2,
        KeyCode::Digit3,
        KeyCode::Digit4,
        KeyCode::Digit5,
        KeyCode::Digit6,
        KeyCode::Digit7,
        KeyCode::Digit8,
        KeyCode::Digit9,
    ]
    .iter()
    .enumerate()
    {
        if input.pressed(*key) {
            play.build_mode.select_slot(idx);
        }
    }
    if input.pressed(KeyCode::KeyR) {
        play.build_mode.rotate_90();
    }
}

/// Mouse clicks place and remove parts, the interact key toggles doors, then the raycast updates.
fn place_and_remove(
    input: &Input,
    render: &RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
) {
    // rotctl `build` places for free (no bag check); a click pays as usual.
    let ctl_ready = play.build_mode.ctl_place_ready();
    let clicked = ui.cursor_captured && input.mouse_pressed(MouseButton::Left);
    if clicked || ctl_ready {
        // V10 W5 B3: trap parts are placed by the trap runtime, base parts by the build mode.
        let bag = if ctl_ready && !clicked { None } else { play.play.as_mut().map(|p| &mut p.inventory) };
        let placed = if crate::traps::is_trap_part(play.build_mode.selected_part()) {
            crate::traps::try_place(&mut play.build_mode, &mut play.traps, bag)
        } else {
            build_mode::try_place(&mut play.build_mode, bag)
        };
        if placed {
            play.build_mode.clear_ctl_place();
            if let Some(z) = actors.zombies.as_mut() {
                z.forget_flow();
            }
            if let Some(ps) = play.play.as_mut() {
                ps.anim_cue = Some(humanoid::ActionCue::Build);
                let eng_xp = ps.camp.skills.perks().xp_rewards().build_place;
                ps.camp.skills.add_xp("engineering", eng_xp);
            }
            // V10 RD: a placed dock is a raft parking spot too.
            if let Some((pos, yaw)) = play.build_mode.new_dock.take() {
                actors.rafts.add_dock(pos, yaw);
            }
        }
        if placed
            && let (Some(toast), Some(play_state)) = (
                play.build_mode.toast.clone(),
                play.play.as_mut(),
            )
        {
            play_state.show_toast(toast);
        }
    }
    if ui.cursor_captured && input.mouse_pressed(MouseButton::Right) {
        let removed = if crate::traps::is_trap_part(play.build_mode.selected_part()) {
            crate::traps::try_remove(
                &mut play.build_mode,
                &mut play.traps,
                play.play.as_mut().map(|p| &mut p.inventory),
            )
        } else {
            build_mode::try_remove(
                &mut play.build_mode,
                play.play.as_mut().map(|p| &mut p.inventory),
            )
        };
        if removed {
            if let Some(z) = actors.zombies.as_mut() {
                z.forget_flow();
            }
            // V10 RD: a removed dock stops being a raft parking spot.
            if let Some(pos) = play.build_mode.removed_dock.take() {
                actors.rafts.remove_dock_near(pos);
            }
            if let (Some(toast), Some(play_state)) = (
                play.build_mode.toast.clone(),
                play.play.as_mut(),
            ) {
                play_state.show_toast(toast);
            }
        }
    }
    if input.pressed(ui.keys.interact) {
        let toggled = build_mode::try_toggle_door(&mut play.build_mode);
        if toggled {
            if let Some(z) = actors.zombies.as_mut() {
                z.forget_flow();
            }
            if let (Some(toast), Some(play_state)) = (
                play.build_mode.toast.clone(),
                play.play.as_mut(),
            ) {
                play_state.show_toast(toast);
            }
        }
    }
    if input.pressed(KeyCode::KeyU) {
        let upgraded = build_mode::try_upgrade(
            &mut play.build_mode,
            play.play.as_mut().map(|p| &mut p.inventory),
        );
        if upgraded && let Some(ps) = play.play.as_mut() {
            let eng_xp = ps.camp.skills.perks().xp_rewards().build_upgrade;
            ps.camp.skills.add_xp("engineering", eng_xp);
        }
        if let (Some(toast), Some(play_state)) =
            (play.build_mode.toast.clone(), play.play.as_mut())
        {
            play_state.show_toast(toast);
        }
    }
    build_mode::update_raycast(&mut play.build_mode, &render.camera, &world.physics);
}
