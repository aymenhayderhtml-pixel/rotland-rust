//! The handcar's speed line and the upgrade message, drawn at the lower left.

use crate::app::state::ActorsState;

/// Draws the handcar lines. Nothing shows when there is no handcar to talk about.
pub fn draw_hud(ctx: &egui::Context, actors: &ActorsState) {
    let Some(hc) = actors.handcar.as_ref() else {
        return;
    };
    let mut lines = Vec::new();
    if hc.state.rider {
        lines.push(format!(
            "Handcar: {:.0} km/h, stamina {:.0}. W/S pump, E get off.",
            hc.state.speed * 3.6,
            hc.state.stamina
        ));
    }
    if let Some((text, _)) = hc.note.as_ref() {
        lines.push(text.clone());
    }
    if lines.is_empty() {
        return;
    }
    egui::Area::new(egui::Id::unique("handcar_hud"))
        .anchor(egui::Align2::LEFT_BOTTOM, [16.0, -140.0])
        .interactable(false)
        .show(ctx, |ui| {
            for line in lines {
                ui.label(line);
            }
        });
}
