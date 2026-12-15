//! Immediate-mode GUI rendering for HUD, hints, camp screens, player hub, and pause menus.

use engine::egui;

use super::frame_input::apply_hand;
use super::save_load::menu_action;
use super::state::{ActorsState, PlaySide, RenderState, SessionState, UiState, WorldState};
use crate::hub_ui;

mod camp;
mod hub;
mod hud;
pub mod job_view;

/// A tip's key names ({interact}, {slot_1}...) as the keys this game uses.
pub fn fill_keys(text: &str) -> String {
    let keys = [
        ("{interact}", "E"),
        ("{inventory}", "Tab"),
        ("{sprint}", "Shift"),
        ("{toggle_camera}", "V"),
        ("{dog_stay}", "G"),
    ];
    let mut out = text.to_string();
    for (k, v) in keys {
        out = out.replace(k, v);
    }
    for n in 1..=6 {
        out = out.replace(&format!("{{slot_{n}}}"), &n.to_string());
    }
    out
}

/// A button on the dog's menu or pack screen (Godot DogMenu / DogPackScreen). Returns a status line.
pub fn dog_command(
    dogs: &mut game::Dogs,
    cmd: hub_ui::DogCommand,
    state: &mut hub_ui::HubUiState,
    bag: &mut game::items::Inventory,
) -> Option<String> {
    use hub_ui::DogCommand as C;
    let id = dogs.dog()?.id();
    match cmd {
        C::OpenPack => {
            state.set_screen(hub_ui::HubScreen::DogPack);
            None
        }
        C::Feed => Some(dogs.feed(id, bag).unwrap_or_else(|e| e)),
        C::ToggleStay => {
            dogs.toggle_stay();
            dogs.dog().map(|d| format!("{:?}", d.mode()))
        }
        C::StorePack { bag_slot, count } => {
            let pack = dogs.dog_mut()?.pack_mut();
            Some(move_stack(bag, pack, bag_slot, count))
        }
        C::TakePack { pack_slot, count } => {
            let pack = dogs.dog_mut()?.pack_mut();
            Some(move_stack(pack, bag, pack_slot, count))
        }
        C::Close => {
            state.set_screen(hub_ui::HubScreen::DogMenu);
            None
        }
    }
}

/// Moves `count` (0 = all) of a slot's items into another inventory; what does not fit goes back.
pub fn move_stack(
    from: &mut game::items::Inventory,
    to: &mut game::items::Inventory,
    slot: usize,
    count: u32,
) -> String {
    let Some(stack) = from.slot(slot).cloned() else {
        return String::new();
    };
    let n = if count == 0 {
        stack.count
    } else {
        count.min(stack.count)
    };
    let taken = from.remove_from_slot(slot, n);
    let left = to.add(&stack.item_id, taken);
    if left > 0 {
        from.add(&stack.item_id, left);
    }
    format!("Moved {}", taken - left)
}


/// Draws all egui user interfaces: speech bubbles, HUD, camp screens, player hub, and pause menus.
pub fn draw_ui(
    ctx: &egui::Context,
    render: &mut RenderState,
    world: &mut WorldState,
    actors: &mut ActorsState,
    play: &mut PlaySide,
    ui: &mut UiState,
    session: &mut SessionState,
) {
    let on_main = ui.menus.as_ref().is_some_and(|m| {
        matches!(
            m.screen(),
            crate::menus::Screen::Main
                | crate::menus::Screen::SlotPicker { .. }
                | crate::menus::Screen::NewGameSetup { .. }
        )
    });

    hud::speech_bubbles(ctx, render, actors, play.companions.as_ref(), on_main);
    hud::hud_panel(ctx, render, world, actors, play, ui, session, on_main);

    if !on_main {
        super::frame_input::build_mode::draw_build_mode_ui(
            ctx,
            &play.build_mode,
            play.play.as_ref().map(|p| &p.inventory),
            &render.camera,
        );
    }

    camp::camp_screens(ctx, world, actors, play, ui, on_main);

    if let (Some(o), false) = (&ui.overlays, on_main) {
        hub_ui::draw_overlays(ctx, o);
    }

    let hand = hub::hub_panel(ctx, world, actors, play, ui, session, on_main);
    if let Some(change) = hand {
        apply_hand(change, render, play, actors, world);
    }
    if !on_main
        && let (Some(gs), Some(play_state)) = (ui.gunsmith.as_mut(), play.play.as_mut())
    {
        let kind = gs.kind.clone();
        let view = crate::gunsmith_play::build_view(&kind, play_state);
        if let Some(action) = gs.screen.draw(ctx, &view, Some(&mut ui.icons)) {
            match crate::gunsmith_play::apply_action(
                action,
                &kind,
                play_state,
                actors.combat.as_mut(),
                &mut ui.hud,
            ) {
                Some(status) => gs.screen.state.set_status(status),
                None => {
                    ui.gunsmith = None;
                    ui.cursor_captured = true;
                }
            }
        }
    }
    if !on_main
        && let (Some(ms), Some(play_state)) = (ui.mine_shop.as_mut(), play.play.as_mut())
    {
        let view = play.mine_shop.build_view(play_state);
        if let Some(action) =
            rotland_ui::shop_ui::draw_mine_shop(ctx, ms, &view, Some(&mut ui.icons))
        {
            match play.mine_shop.apply_action(action, play_state, &mut ui.hud) {
                Some(status) => ms.set_status(status),
                None => {
                    ui.mine_shop = None;
                    ui.cursor_captured = true;
                }
            }
        }
    }
    if !on_main {
        crate::vehicle_bay::input::draw(ctx, ui, actors, play); // V10 P1 PE: vehicle bay screen
    }
    let Some(m) = ui.menus.as_mut() else { return };
    if matches!(m.screen(), crate::menus::Screen::NewGameSetup { .. }) {
        // V10 P3 RH: legacy boons unlocked by past endings, for the one-of picker
        let boons = crate::endgame::boons_in_save_dir(&crate::app::bug_snapshot_glue::save_dir(session));
        m.new_game.set_boons(boons);
    } else {
        // Off the screen: the next opening reads the legacy file again (new endings may unlock more).
        m.new_game.boons_loaded = false;
    }
    let action = m.ui(ctx, &session.slot_cards);
    let picked_boon = m.new_game.picked_boon.clone();
    if let Some(action) = action {
        if matches!(&action, crate::menus::MenuAction::NewGame { .. }) {
            play.endgame.set_next_boon(picked_boon);
        }
        menu_action(action, session, world, actors, play, ui);
    }
    // F1 developer panel (R12-03)
    if !on_main
        && crate::dev_panel::update_dev_panel(
            ctx,
            &mut ui.dev_panel,
            render,
            world,
            actors,
            play,
            session,
        )
    {
        ui.cursor_captured = false;
    }
}
