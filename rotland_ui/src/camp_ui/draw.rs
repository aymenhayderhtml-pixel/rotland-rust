//! Central draw dispatcher and layout for camp screens (egui 0.37).

use engine::egui::{
    self, Align2, Color32, CornerRadius, Frame, Id, Margin, Order, RichText, Sense, Stroke, vec2,
};

use super::action::CampAction;
use super::camp_jobs_panel::draw_camp_jobs;
use super::draw_bank::draw_bank;
use super::jobs::draw_jobs;
use super::draw_crafting::draw_crafting;
use super::draw_shop::draw_shop;
use super::draw_upgrades::draw_upgrades_screen;
use super::screen::CampScreen;
use super::state::CampUiState;
use super::view::CampView;

#[path = "guild/mod.rs"]
pub mod guild;

use self::guild::draw_guild;

pub const PANEL_WIDTH: f32 = 760.0;
pub const PANEL_HEIGHT: f32 = 600.0;

pub use crate::color::parse_hex_color;

/// Central drawing function for the camp screens.
/// Returns an action if a button was clicked, or None if no action was triggered this frame.
pub fn draw(
    ctx: &egui::Context,
    screen: CampScreen,
    state: &mut CampUiState,
    view: &CampView,
) -> Option<CampAction> {
    // 1. Esc key closes any open camp screen
    if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
        return Some(CampAction::Close);
    }

    // Sync state screen when caller requests a different screen
    if state.requested_screen != Some(screen) {
        state.requested_screen = Some(screen);
        state.set_screen(screen);
    }

    // Camp Board uses the shared menu theme and a responsive 4-column layout.
    if state.screen == CampScreen::Upgrades {
        return draw_upgrades_screen(ctx, state, view);
    }

    let active_screen = state.screen;

    // 2. Fullscreen dim background
    let screen_rect = ctx.content_rect();
    draw_background(ctx, screen_rect);

    // 3. Centered panel contents
    draw_panel(ctx, active_screen, screen_rect, state, view)
}

/// Fullscreen dim background behind the camp panel.
fn draw_background(ctx: &egui::Context, screen_rect: egui::Rect) {
    let bg_color = Color32::from_rgba_unmultiplied(0, 0, 0, 140);
    egui::Area::new(Id::unique("camp_background"))
        .fixed_pos(screen_rect.min)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.painter().rect_filled(screen_rect, 0.0, bg_color);
            ui.allocate_rect(screen_rect, Sense::click_and_drag());
        });
}

/// Centered camp panel: header, body, status line and footer.
fn draw_panel(
    ctx: &egui::Context,
    active_screen: CampScreen,
    screen_rect: egui::Rect,
    state: &mut CampUiState,
    view: &CampView,
) -> Option<CampAction> {
    let mut action = None;
    egui::Area::new(Id::unique("camp_content"))
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .order(Order::Foreground)
        .show(ctx, |ui| {
            Frame::NONE
                .fill(Color32::from_rgb(23, 26, 31))
                .inner_margin(Margin::same(14))
                .corner_radius(CornerRadius::same(8))
                .stroke(Stroke::new(2.0, Color32::from_rgb(89, 97, 107)))
                .show(ui, |ui| {
                    let panel_w = if active_screen == CampScreen::Guild {
                        (screen_rect.width() - 48.0).clamp(PANEL_WIDTH, 1160.0)
                    } else {
                        PANEL_WIDTH
                    };
                    let panel_min_h = if active_screen == CampScreen::Guild {
                        (screen_rect.height() - 60.0).clamp(PANEL_HEIGHT - 40.0, 640.0)
                    } else {
                        PANEL_HEIGHT - 40.0
                    };
                    ui.set_width(panel_w);
                    ui.set_min_height(panel_min_h);

                    // --- Header ---
                    draw_header(ui, active_screen, state, view);

                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);

                    // --- Body ---
                    if let Some(act) = draw_body(ui, active_screen, state, view) {
                        action = Some(act);
                    }

                    ui.add_space(8.0);

                    // --- Status line ---
                    draw_status_line(ui, state);

                    ui.add_space(6.0);

                    // --- Footer ---
                    if draw_footer(ui) {
                        action = Some(CampAction::Close);
                    }
                });
        });

    action
}

/// Header row: screen title, tab buttons and the player's dollars.
fn draw_header(
    ui: &mut egui::Ui,
    active_screen: CampScreen,
    state: &mut CampUiState,
    view: &CampView,
) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(active_screen.title())
                .size(22.0)
                .color(Color32::WHITE)
                .strong(),
        );

        ui.add_space(16.0);

        // Tab buttons
        let tabs = [
            CampScreen::Shop,
            CampScreen::Bank,
            CampScreen::Crafting,
            CampScreen::Bounties,
            CampScreen::Upgrades,
            CampScreen::Workers,
            CampScreen::Guild,
        ];
        for tab in tabs {
            let is_active = state.screen == tab;
            let btn = egui::Button::new(
                RichText::new(tab.tab_name())
                    .size(14.0)
                    .color(if is_active {
                        Color32::from_rgb(143, 194, 74)
                    } else {
                        Color32::from_rgb(180, 185, 190)
                    }),
            );
            if ui.add(btn).clicked() {
                state.switch_tab(tab);
            }
        }

        // Dollars label on the right
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("Your dollars: ${}", view.player_dollars()))
                    .size(18.0)
                    .color(Color32::from_rgb(255, 230, 102))
                    .strong(),
            );
        });
    });
}

/// Body content for the active camp screen.
fn draw_body(
    ui: &mut egui::Ui,
    active_screen: CampScreen,
    state: &mut CampUiState,
    view: &CampView,
) -> Option<CampAction> {
    match active_screen {
        CampScreen::Shop => draw_shop(ui, state, view),
        CampScreen::Bank => draw_bank(ui, state, view),
        CampScreen::Crafting => draw_crafting(ui, state, view),
        CampScreen::Bounties => draw_jobs(ui, state, view),
        CampScreen::Workers => draw_camp_jobs(ui, state, view),
        CampScreen::Upgrades => None,
        CampScreen::Guild => draw_guild(ui, state, view),
    }
}

/// Status message under the body, or empty space when there is none.
fn draw_status_line(ui: &mut egui::Ui, state: &CampUiState) {
    if !state.status().is_empty() {
        ui.label(
            RichText::new(state.status())
                .size(15.0)
                .color(Color32::from_rgb(217, 242, 217)),
        );
    } else {
        ui.add_space(22.0);
    }
}

/// Footer with the Close button. Returns true when Close was clicked.
fn draw_footer(ui: &mut egui::Ui) -> bool {
    let mut close_clicked = false;
    ui.horizontal(|ui| {
        let close_btn = egui::Button::new(RichText::new("Close (Esc)").size(14.0))
            .min_size(vec2(100.0, 34.0));
        if ui.add(close_btn).clicked() {
            close_clicked = true;
        }
    });
    close_clicked
}
