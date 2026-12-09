//! Small faction reputation panel for the hub Profile tab (V10 N1).

use engine::egui::{self, Color32, RichText};

use super::view::{FactionRepView, HubView};

/// The rep as text: "+25", "-10" or "0".
pub fn format_rep(rep: i32) -> String {
    if rep > 0 {
        format!("+{rep}")
    } else {
        rep.to_string()
    }
}

/// Draws the four-faction rep list. Draws nothing when no faction data reached the view.
pub fn draw_factions(ui: &mut egui::Ui, view: &HubView) {
    if view.factions.is_empty() {
        return;
    }
    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    ui.label(
        RichText::new("Factions")
            .size(15.0)
            .strong()
            .color(Color32::from_rgb(204, 217, 230)),
    );
    ui.add_space(4.0);
    for faction in &view.factions {
        draw_row(ui, faction);
    }
}

/// One line: color dot, name, tier and signed rep.
fn draw_row(ui: &mut egui::Ui, faction: &FactionRepView) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
        ui.painter().circle_filled(
            rect.center(),
            5.0,
            crate::color::parse_hex_color(&faction.color),
        );
        ui.label(
            RichText::new(faction.name.as_str())
                .size(14.0)
                .color(Color32::from_rgb(210, 214, 220)),
        );
        ui.label(
            RichText::new(faction.tier.as_str())
                .size(13.0)
                .color(Color32::from_rgb(160, 165, 170)),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let color = if faction.rep >= 0 {
                Color32::from_rgb(143, 194, 74)
            } else {
                Color32::from_rgb(214, 110, 95)
            };
            ui.label(RichText::new(format_rep(faction.rep)).size(14.0).strong().color(color));
        });
    });
}
