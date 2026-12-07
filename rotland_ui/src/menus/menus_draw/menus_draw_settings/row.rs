//! Shared settings row: label on the left, control on the right, optional muted help line.

use engine::egui::{self, Align, Layout, RichText, TextWrapMode};

use super::super::theme;

/// Renders one settings row: label on the left, control on the right, optional muted help line below.
pub(super) fn setting_row(
    ui: &mut egui::Ui,
    row_w: f32,
    scale: f32,
    label: &str,
    help: Option<&str>,
    control: impl FnOnce(&mut egui::Ui),
) {
    ui.vertical(|ui| {
        ui.set_width(row_w);
        ui.horizontal(|ui| {
            ui.set_width(row_w);
            ui.set_min_height(30.0 * scale); // new: DECISIONS 2026-11-21
            ui.add(
                egui::Label::new(
                    RichText::new(label)
                        .size(theme::FONT_BODY * scale)
                        .color(theme::TEXT_PRIMARY),
                )
                .wrap_mode(TextWrapMode::Extend),
            );
            ui.with_layout(Layout::right_to_left(Align::Center), control);
        });

        if let Some(help_text) = help {
            ui.add(
                egui::Label::new(
                    RichText::new(help_text)
                        .size(theme::FONT_HELP * scale)
                        .color(theme::TEXT_MUTED),
                )
                .wrap_mode(TextWrapMode::Truncate),
            );
        }

        ui.add_space(6.0 * scale);
        theme::paint_divider(ui, row_w, scale);
        ui.add_space(6.0 * scale);
    });
}
