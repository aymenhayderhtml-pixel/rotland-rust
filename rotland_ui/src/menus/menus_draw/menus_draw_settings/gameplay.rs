//! Settings · Gameplay tab.

use engine::egui::{self, Frame, RichText, Stroke, TextWrapMode};

use crate::menus::theme;
use super::row::setting_row;
use crate::menus::Menus;

pub(super) fn draw_gameplay_tab(
    menus: &mut Menus,
    ui: &mut egui::Ui,
    row_w: f32,
    scale: f32,
) -> bool {
    let mut changed = false;

    setting_row(
        ui,
        row_w,
        scale,
        "Show FPS",
        Some("Displays the live frame-rate counter on the HUD."),
        |ui| {
            if ui.checkbox(&mut menus.settings.show_fps, "").changed() {
                changed = true;
            }
        },
    );

    setting_row(
        ui,
        row_w,
        scale,
        "Show mini-map",
        Some("Shows the navigation mini-map while exploring."),
        |ui| {
            if ui.checkbox(&mut menus.settings.show_minimap, "").changed() {
                changed = true;
            }
        },
    );

    ui.add_space(16.0 * scale);
    Frame::NONE
        .fill(theme::CARD_BG)
        .stroke(Stroke::new(1.0, theme::BORDER))
        .corner_radius(theme::radius(theme::CORNER_CONTROL, scale))
        .inner_margin(theme::margin(14.0, scale))
        .show(ui, |ui| {
            ui.set_width(row_w - 28.0 * scale);
            ui.add(
                egui::Label::new(
                    RichText::new("DEVELOPER SHORTCUTS")
                        .size(12.0 * scale) // new: DECISIONS 2026-11-21
                        .color(theme::ACCENT)
                        .strong(),
                )
                .wrap_mode(TextWrapMode::Extend),
            );
            ui.add_space(4.0 * scale);
            ui.label(
                RichText::new(
                    "F5 save · F9 load · F8 new game · K hurt · H heal · Z spawn zombie · \
                     N noise · T skip 3 hours · F6 test map · F7 kit.",
                )
                .size(theme::FONT_HELP * scale)
                .color(theme::TEXT_MUTED),
            );
        });

    changed
}
