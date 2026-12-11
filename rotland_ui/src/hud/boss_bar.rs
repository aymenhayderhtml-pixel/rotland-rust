//! Boss health bar across the top of the screen (V10 QA). Shown only while a boss is near; the
//! rotland side decides when (see `rotland/src/bosses/draw.rs`).

use engine::egui::{self, Align2};

/// Draws the boss name with its health bar, centred at the top. `frac` is health from 0 to 1.
pub fn draw(ctx: &egui::Context, name: &str, frac: f32) {
    egui::Area::new(egui::Id::unique("boss_hud_bar"))
        .anchor(Align2::CENTER_TOP, [0.0, 14.0])
        .interactable(false)
        .show(ctx, |ui| {
            ui.add_sized([420.0, 22.0], egui::ProgressBar::new(frac.clamp(0.0, 1.0)).text(name));
        });
}
