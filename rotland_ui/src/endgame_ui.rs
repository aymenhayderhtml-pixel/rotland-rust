//! The ending screen: title, text, run stats and a "Keep playing" button.

use egui::Align2;

/// Draws the ending screen. Returns true when the player clicks "Keep playing".
pub fn draw_ending(ctx: &egui::Context, title: &str, text: &str, stats: &[String], button: &str) -> bool {
    let mut keep = false;
    egui::Window::new(title)
        .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .show(ctx, |ui| {
            ui.label(text);
            ui.add_space(8.0);
            for line in stats {
                ui.label(line);
            }
            ui.add_space(8.0);
            if ui.button(button).clicked() {
                keep = true;
            }
        });
    keep
}
