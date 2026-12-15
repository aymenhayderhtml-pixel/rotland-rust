//! War log tab inside the region map side panel (lists recent region events newest first).

use engine::egui::{self, Color32, RichText};

use super::state::{WarLogEntry, TEXT_CREAM, TEXT_MUTED};

/// Draws the rolling war log in newest-first order.
pub(super) fn draw_war_log_panel(ui: &mut egui::Ui, entries: &[WarLogEntry]) {
    ui.label(RichText::new("War Log").size(16.0).strong().color(TEXT_CREAM));
    ui.label(
        RichText::new("Latest region events (newest first)")
            .size(12.0)
            .color(TEXT_MUTED),
    );
    ui.add_space(8.0);

    if entries.is_empty() {
        ui.label(
            RichText::new("No region events yet.")
                .size(13.0)
                .color(TEXT_MUTED),
        );
        return;
    }

    let day_col = Color32::from_rgb(232, 194, 108);
    for (idx, entry) in entries.iter().rev().enumerate() {
        if idx > 0 {
            ui.add_space(4.0);
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("Day {}", entry.day))
                    .size(12.5)
                    .strong()
                    .color(day_col),
            );
            ui.label(RichText::new(&entry.text).size(12.5).color(TEXT_CREAM));
        });
    }
}
