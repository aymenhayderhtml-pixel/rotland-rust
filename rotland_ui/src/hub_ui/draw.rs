//! Central draw dispatcher and layout for player hub and modal screens.

use engine::egui::{
    self, vec2, Align2, Color32, CornerRadius, Frame, Margin, Order, RichText, Sense, Stroke,
};

use super::action::HubAction;
use super::draw_bag::draw_bag;
use super::draw_bounties::draw_bounties;
use super::draw_dog::{draw_dog_menu, draw_dog_name_dialog, draw_dog_pack};
use super::draw_journal::draw_journal;
use super::draw_profile::draw_profile;
use super::draw_skills::draw_skills;
use super::draw_trunk::draw_trunk;
pub use super::draw_overlays::draw_overlays;
use super::screen::{HubScreen, HubTab};
use super::state::HubUiState;
use super::view::HubView;

pub const PANEL_WIDTH: f32 = 900.0;
pub const PANEL_HEIGHT: f32 = 620.0;

pub use crate::color::parse_hex_color;

/// Central drawing function for the player hub and related modal screens.
/// Returns an action if an interactive button was activated, or None otherwise.
pub fn draw(
    ctx: &egui::Context,
    state: &mut HubUiState,
    view: &HubView,
    icons: &mut crate::hud::IconCache,
) -> Option<HubAction> {
    // 1. Esc key closes any open hub screen (unless a pin-label popup is active on Map)
    let editing_map_pin = state.tab == HubTab::Map && state.map_ui.pin_draft.is_some();
    if !editing_map_pin && ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        return Some(HubAction::Close);
    }

    // Modal screens dispatch directly
    match state.screen {
        HubScreen::Trunk => return draw_trunk(ctx, state, view),
        HubScreen::DogMenu => return draw_dog_menu(ctx, state, view),
        HubScreen::DogPack => return draw_dog_pack(ctx, state, view),
        HubScreen::DogNameDialog => return draw_dog_name_dialog(ctx, state, view),
        HubScreen::Tab(_) => {}
    }

    // 2. Q and E switch tabs while the main hub is open (unless typing in a text field)
    if !ctx.egui_wants_keyboard_input() {
        if ctx.input(|i| i.key_pressed(egui::Key::Q)) {
            state.prev_tab();
        }
        if ctx.input(|i| i.key_pressed(egui::Key::E)) {
            state.next_tab();
        }
    }

    // 3. Fullscreen dim background
    draw_background(ctx);

    // 4. Centered panel frame
    draw_panel(ctx, state, view, icons)
}

/// Fullscreen dim background behind the hub panel.
fn draw_background(ctx: &egui::Context) {
    let screen_rect = ctx.content_rect();
    let bg_color = Color32::from_rgba_unmultiplied(0, 0, 0, 150);
    egui::Area::new(egui::Id::unique("hub_background"))
        .fixed_pos(screen_rect.min)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.painter().rect_filled(screen_rect, 0.0, bg_color);
            ui.allocate_rect(screen_rect, Sense::click_and_drag());
        });
}

/// Centered hub panel: tab bar, body content, status line and footer.
fn draw_panel(
    ctx: &egui::Context,
    state: &mut HubUiState,
    view: &HubView,
    icons: &mut crate::hud::IconCache,
) -> Option<HubAction> {
    let mut action = None;
    egui::Area::new(egui::Id::unique("hub_content"))
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .order(Order::Foreground)
        .show(ctx, |ui| {
            Frame::NONE
                .fill(Color32::from_rgb(23, 26, 31))
                .inner_margin(Margin::same(14))
                .corner_radius(CornerRadius::same(8))
                .stroke(Stroke::new(2.0, Color32::from_rgb(89, 97, 107)))
                .show(ui, |ui| {
                    ui.set_width(panel_width(ctx));
                    ui.set_min_height(PANEL_HEIGHT - 40.0);

                    // --- Header: Tab Bar ---
                    draw_tab_bar(ui, state, view);

                    ui.add_space(8.0);
                    ui.separator();
                    ui.add_space(8.0);

                    // --- Body Content ---
                    if let Some(act) = draw_body(ui, state, view, icons) {
                        action = Some(act);
                    }

                    ui.add_space(8.0);

                    // --- Status line ---
                    draw_status_line(ui, state);

                    ui.add_space(4.0);

                    // --- Footer: Hints and Close button ---
                    if draw_footer(ui) {
                        action = Some(HubAction::Close);
                    }
                });
        });

    action
}

/// Panel width: the design width, or the window width less a margin when the window is narrower.
fn panel_width(ctx: &egui::Context) -> f32 {
    (ctx.content_rect().width() - 32.0).clamp(480.0, PANEL_WIDTH)
}

/// Header row: tab buttons and the player's cash.
fn draw_tab_bar(ui: &mut egui::Ui, state: &mut HubUiState, view: &HubView) {
    ui.horizontal(|ui| {
        let pending_perks = view.skills.map_or(0, |s| s.total_pending_perks());
        for tab in HubTab::ALL {
            let is_active = state.tab == tab;
            let label = if tab == HubTab::Skills && pending_perks > 0 {
                format!("{} ({pending_perks})", tab.tab_name())
            } else {
                tab.tab_name().to_string()
            };
            let btn = egui::Button::new(
                RichText::new(label)
                    .size(14.0)
                    .color(if is_active {
                        Color32::from_rgb(143, 194, 74)
                    } else if tab == HubTab::Skills && pending_perks > 0 {
                        Color32::from_rgb(255, 214, 92)
                    } else {
                        Color32::from_rgb(180, 185, 190)
                    }),
            );
            if ui.add(btn).clicked() {
                state.set_tab(tab);
            }
        }

        // Player cash display on the right
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("Your dollars: ${}", view.player_dollars()))
                    .size(16.0)
                    .strong()
                    .color(Color32::from_rgb(255, 230, 102)),
            );
        });
    });
}

/// Body content for the active tab.
fn draw_body(
    ui: &mut egui::Ui,
    state: &mut HubUiState,
    view: &HubView,
    icons: &mut crate::hud::IconCache,
) -> Option<HubAction> {
    match state.tab {
        HubTab::Profile => draw_profile(ui, state, view),
        HubTab::Bag => draw_bag(ui, state, view, icons),
        HubTab::Skills => draw_skills(ui, state, view),
        HubTab::Bounties => draw_bounties(ui, state, view),
        HubTab::Map => match &view.map {
            // The map fills the hub's content area (not more: inside an Area the space is unbounded)
            Some(map) => match ui.allocate_ui(vec2(ui.available_width().min(1100.0), 560.0), |ui| crate::map_ui::draw_map(ui, &mut state.map_ui, map)).inner {
                Some(crate::map_ui::MapAction::Close) => Some(HubAction::Close),
                Some(a) => Some(HubAction::Map(a)),
                None => None,
            },
            None => {
                ui.label(RichText::new("No map yet").color(Color32::GRAY));
                None
            }
        },
        HubTab::Journal => {
            draw_journal(ui, state, view);
            None
        }
        HubTab::Settings => {
            ui.vertical_centered(|ui| {
                ui.add_space(80.0);
                ui.label(RichText::new("Settings").size(24.0).strong().color(Color32::WHITE));
                ui.add_space(10.0);
                ui.label(
                    RichText::new("Game is paused while settings are open.")
                        .size(14.0)
                        .color(Color32::GRAY),
                );
            });
            None
        }
    }
}

/// Status message under the body, or empty space when there is none.
fn draw_status_line(ui: &mut egui::Ui, state: &HubUiState) {
    if !state.status().is_empty() {
        ui.label(
            RichText::new(state.status())
                .size(14.0)
                .color(Color32::from_rgb(217, 242, 217)),
        );
    } else {
        ui.add_space(20.0);
    }
}

/// Footer hints and the Close button. Returns true when Close was clicked.
fn draw_footer(ui: &mut egui::Ui) -> bool {
    let mut close_clicked = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(
                "Q and E switch tabs. Tab or Esc closes. Bag: click to select, right-click to use, drag to move.",
            )
            .size(12.0)
            .color(Color32::from_rgb(160, 165, 170)),
        );

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let close_btn = egui::Button::new(RichText::new("Close (Esc)").size(13.0))
                .min_size(vec2(100.0, 30.0));
            if ui.add(close_btn).clicked() {
                close_clicked = true;
            }
        });
    });
    close_clicked
}
