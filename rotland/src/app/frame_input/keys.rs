//! Player keys, menus, and per-frame input handling.

use engine::Input;
use game::Actions;
use winit::event::MouseButton;
use winit::keyboard::KeyCode;

use super::super::state::{
    ActorsState, KeyMap, PlaySide, RenderState, SessionState, UiState, WorldState,
};
use super::{InputOutcome, hotbar};
use crate::hub_ui;

/// True when `binding`'s key was pressed this frame and Shift state matches `binding.1`.
pub(crate) fn binding_pressed(input: &Input, binding: (KeyCode, bool)) -> bool {
    let shift = input.held(KeyCode::ShiftLeft) || input.held(KeyCode::ShiftRight);
    input.pressed(binding.0) && shift == binding.1
}

/// Reads hardware inputs, handles hotkeys for hub and menus, and constructs player Actions.
pub fn process_input(
    input: &Input,
    dt: f32,
    render: &mut RenderState,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &mut SessionState,
) -> InputOutcome {
    let _phase = engine::timing::PhaseScope::new("input");
    // v3.1 T1: while the bug note box is open the game takes no input
    if crate::bug_snapshot::note::is_open() {
        return InputOutcome::MenuOpen;
    }

    let (keys, in_car, build_key, dev_typing) = prepare_input(input, actors, play, ui, session);
    handle_hotkeys(input, &keys, in_car, build_key, dev_typing, world, actors, play, ui);
    if handle_escape_and_menus(input, dt, render, ui, session, play) {
        return InputOutcome::MenuOpen;
    }
    let mut actions = build_actions(input, dt, &keys, in_car, dev_typing, ui, session);
    let dead = actors.combat.as_ref().is_some_and(|c| c.is_dead());
    let panel_open = play.play.as_ref().is_some_and(|p| p.main_quest.panel_open());
    let region_open = play.region_play.view_open;
    if dead || panel_open || region_open {
        actions = Actions::default();
    }
    if region_open {
        ui.cursor_captured = false;
    }
    // V10 N4: hold Z for the companion / dog order wheel (mouse aims, release picks).
    let blocked = ui.screen_open() || region_open || ui.menus.as_ref().is_some_and(|m| m.is_open());
    crate::companion_orders::on_order_input(input, &keys, dt, blocked || dead, world, actors, play);
    if play.companion_orders.wheel.is_open() {
        // While the wheel is open the mouse aims it instead of turning the camera.
        actions.look_delta = (0.0, 0.0);
    }
    if !region_open {
        handle_dog_keys(input, &keys, dev_typing, actors, play, ui);
        crate::vehicle_bay::input::on_key(input, dev_typing, actors, ui); // V10 P1 PE: Y opens the vehicle bay
        super::build::handle_build_mode(input, render, world, actors, play, ui);
    }
    hotbar::finish(
        input, actions, dead, dev_typing, render, world, actors, play, ui, session,
    )
}

/// Loads the key map, handles a pending menu key, and applies a loaded save's build state.
fn prepare_input(
    input: &Input,
    actors: &ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &SessionState,
) -> (KeyMap, bool, KeyCode, bool) {
    // The player's own keys (Settings > Controls)
    ui.keys = ui
        .menus
        .as_ref()
        .map(|m| KeyMap::from_bindings(&m.keys))
        .unwrap_or_default();
    let keys = ui.keys.clone();
    // In a car, the L (headlights), R (flip recovery) and V (camera) keys belong to the vehicle,
    // not to the on-foot hotkeys
    let in_car = actors.riding.car_id().is_some();
    if let Some(m) = ui.menus.as_mut() {
        m.pressed_key = if m.is_open() {
            input.pressed_keys().into_iter().next()
        } else {
            None
        };
    }
    if !play.build_mode.save_loaded
        && let Some(file) = session.loaded_save.as_ref()
        && let Some(base) = file.systems.base.as_ref()
    {
        play.build_mode.load_from_save(base);
        super::super::frame_siege::clear(play);
    }
    play.build_mode.check_build_test_flag(play.play.as_mut().map(|p| &mut p.inventory));

    let build_key = ui
        .menus
        .as_ref()
        .and_then(|m| m.keys.keycode_of("build_mode"))
        .unwrap_or(KeyCode::KeyB);
    let dev_typing = ui.dev_panel.open && ui.dev_panel.wants_keyboard_input;
    (keys, in_car, build_key, dev_typing)
}

/// Build toggle, hub tabs, squad keys, the developer panel, and the map reveal shortcut.
fn handle_hotkeys(
    input: &Input,
    keys: &KeyMap,
    in_car: bool,
    build_key: KeyCode,
    dev_typing: bool,
    world: &WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
) {
    use crate::hub_ui::{HubScreen, HubTab};
    if !dev_typing {
        if input.pressed(build_key)
            && !play.region_play.view_open
            && ui.camp_ui.is_none()
            && ui.gunsmith.is_none()
            && ui.mine_shop.is_none()
            && !ui.menus.as_ref().is_some_and(|m| m.is_open())
        {
            play.build_mode.toggle();
            if play.build_mode.active {
                ui.cursor_captured = true;
            }
        }
        for (key, tab) in [
            (keys.inventory, HubTab::Bag),
            (keys.skills, HubTab::Skills),
            (keys.bounties, HubTab::Bounties),
            (keys.profile, HubTab::Profile),
            (keys.map, HubTab::Map),
        ] {
            if input.pressed(key)
                && !play.region_play.view_open
                && ui.camp_ui.is_none()
                && ui.gunsmith.is_none()
                && ui.mine_shop.is_none()
                && !ui.menus.as_ref().is_some_and(|m| m.is_open())
                && !(in_car && key == keys.skills)
            {
                ui.hub = match &ui.hub {
                    Some(h) if h.screen() == HubScreen::Tab(tab) => None,
                    _ => Some(hub_ui::HubUiState::new(HubScreen::Tab(tab))),
                };
                if ui.hub.is_none() && actors.open_trunk.is_some() {
                    actors.open_trunk = None;
                }
            }
        }
    }
    // V3 W1: F7 toggles the region territory view
    if input.pressed(KeyCode::F7) && !ui.menus.as_ref().is_some_and(|m| m.is_open()) {
        play.region_play.view_open = !play.region_play.view_open;
        if play.region_play.view_open {
            ui.cursor_captured = false;
        } else if !ui.screen_open() && !ui.dev_panel.open {
            ui.cursor_captured = true;
        }
    }
    // R59: N switches the nearby recruits between Follow, Hold and Stay back
    super::super::frame_squad_keys::on_squad_key(input, ui, actors, play);
    // F1 toggles the developer panel (not while a menu is open)
    if input.pressed(KeyCode::F1) && !ui.menus.as_ref().is_some_and(|m| m.is_open()) {
        ui.dev_panel.open = !ui.dev_panel.open;
        ui.cursor_captured = !ui.dev_panel.open;
        if !ui.dev_panel.open {
            ui.dev_panel.wants_keyboard_input = false;
        }
    }
    // Ctrl+Shift+M reveals the whole map for play tests (owner ask 2026-11-29)
    let ctrl = input.held(KeyCode::ControlLeft) || input.held(KeyCode::ControlRight);
    let shift = input.held(KeyCode::ShiftLeft) || input.held(KeyCode::ShiftRight);
    if ctrl && shift && input.pressed(KeyCode::KeyM) {
        crate::map_reveal::reveal_whole_map(world, actors, play);
    }
}

/// Esc leaves build mode or closes the menus; true when a menu is open and the frame is paused.
fn handle_escape_and_menus(
    input: &Input,
    dt: f32,
    render: &mut RenderState,
    ui: &mut UiState,
    session: &mut SessionState,
    play: &mut PlaySide,
) -> bool {
    let mut build_escaped = false;
    // A menu opening while the order wheel is held cancels it (no order is picked on release).
    if play.companion_orders.wheel.is_open()
        && (ui.screen_open() || ui.menus.as_ref().is_some_and(|m| m.is_open()))
    {
        play.companion_orders.wheel.cancel();
    }
    if input.pressed(KeyCode::Escape) && play.build_mode.active && !ui.screen_open() {
        play.build_mode.set_active(false);
        build_escaped = true;
    }
    // Esc closes an open camp or hub screen (the screen itself sees the key), otherwise the menus
    if input.pressed(KeyCode::Escape)
        && !build_escaped
        && !ui.screen_open()
        && !ui.menus.as_ref().is_some_and(|m| m.keys_ui.is_waiting())
        && !play.play.as_ref().is_some_and(|p| p.main_quest.panel_open())
        && !play.region_play.view_open
        && let Some(m) = ui.menus.as_mut()
    {
        let was_open = m.is_open();
        m.on_escape();
        if !was_open && m.is_open() {
            if let Some(slots) = &session.slots {
                session.slot_cards = crate::session::summaries(slots);
            }
        } else if was_open && !m.is_open() {
            ui.cursor_captured = true;
        }
    }
    if ui.menus.as_ref().is_some_and(|m| m.is_open()) {
        if dt > 0.0 {
            render.fps += (1.0 / dt - render.fps) * (dt * 2.0).min(1.0);
        }
        return true;
    }
    false
}

/// Cursor capture, play time, movement actions, and mouse/arrow-key look.
fn build_actions(
    input: &Input,
    dt: f32,
    keys: &KeyMap,
    in_car: bool,
    dev_typing: bool,
    ui: &mut UiState,
    session: &mut SessionState,
) -> Actions {
    if !ui.cursor_captured && !ui.dev_panel.open && input.mouse_pressed(MouseButton::Left) {
        ui.cursor_captured = true;
    }
    session.play_time += dt as f64;

    let mut actions = if dev_typing {
        Actions::default()
    } else {
        game::input::actions_from_input(input, &keys.movement)
    };
    // V cycles the car camera while driving; the on-foot camera toggle waits until you're out
    if in_car {
        actions.toggle_camera = false;
    }
    if !ui.cursor_captured || ui.screen_open() {
        actions.look_delta = (0.0, 0.0);
    }
    // Arrow keys look around: works without mouse capture and with the dev panel open,
    // but never in the camp/hub screens or while typing in a dev panel field
    if !dev_typing
        && ui.camp_ui.is_none()
        && ui.hub.is_none()
        && ui.gunsmith.is_none()
        && ui.mine_shop.is_none()
    {
        let key_look = game::input::keyboard_look_delta(
            input.held(keys.movement.look_left),
            input.held(keys.movement.look_right),
            input.held(keys.movement.look_up),
            input.held(keys.movement.look_down),
            dt,
        );
        actions.look_delta.0 += key_look.0;
        actions.look_delta.1 += key_look.1;
    }
    if let Some(m) = &ui.menus {
        let sens = m.settings.mouse_sensitivity;
        actions.look_delta.0 *= sens;
        actions.look_delta.1 *= if m.settings.invert_y { -sens } else { sens };
    }
    if session.autowalk && !dev_typing {
        actions.move_vec.y = -1.0;
    }
    actions
}

/// K sends the dog home; G (with or without Shift) toggles stay / follow.
fn handle_dog_keys(
    input: &Input,
    keys: &KeyMap,
    dev_typing: bool,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &UiState,
) {
    // K: send dog home to camp (dog_home); G: stay / follow (dog_stay), Shift or not
    if !dev_typing
        && !ui.screen_open()
        && let Some(d) = actors.dogs.as_mut()
        && d.sim.has_dog()
    {
        if binding_pressed(input, keys.dog_home) {
            d.sim.go_home();
            if let Some(play_state) = play.play.as_mut() {
                play_state.show_toast("Dog: going home".into());
            }
        } else if input.pressed(keys.dog_stay) {
            d.sim.toggle_stay();
            let mode = d.sim.dog().map(|g| format!("{:?}", g.mode())).unwrap_or_default();
            if let Some(play_state) = play.play.as_mut() {
                play_state.show_toast(if mode == "Stay" {
                    "Dog: stay".into()
                } else {
                    "Dog: follow".into()
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owner_choice_dog_stay_g_works_with_or_without_shift() {
        let mut plain_g = Input::default();
        plain_g.script_press(KeyCode::KeyG);
        assert!(plain_g.pressed(KeyCode::KeyG));

        let mut shift_g = Input::default();
        shift_g.script_hold(KeyCode::ShiftLeft, true);
        shift_g.script_press(KeyCode::KeyG);
        assert!(shift_g.pressed(KeyCode::KeyG));
    }

    #[test]
    fn owner_choice_dog_home_is_k_and_ignores_shift() {
        let home = (KeyCode::KeyK, false);

        let mut plain_k = Input::default();
        plain_k.script_press(KeyCode::KeyK);
        assert!(binding_pressed(&plain_k, home));

        let mut shift_k = Input::default();
        shift_k.script_hold(KeyCode::ShiftRight, true);
        shift_k.script_press(KeyCode::KeyK);
        assert!(!binding_pressed(&shift_k, home));
    }
}
