//! Train HUD (R101): the numbered stop picker, the ride line and a track-block warning.

use engine::egui::{self, Align2, Color32, FontId};

/// The stop picker after pressing E at a station.
#[derive(Clone, Debug, PartialEq)]
pub struct TrainPickerHud {
    pub station: String,
    pub stops: Vec<String>,
}

/// Everything the train HUD shows this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrainHud {
    pub picker: Option<TrainPickerHud>,
    pub status: Option<String>,
    pub block: Option<String>,
}

/// Draws the picker panel, or the short ride/block lines.
pub fn draw_train_hud(ctx: &egui::Context, hud: &TrainHud) {
    if let Some(picker) = &hud.picker {
        egui::Window::new("Train")
            .anchor(Align2::CENTER_CENTER, [0.0, 0.0])
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.label(format!("At {}", picker.station));
                ui.add_space(4.0);
                for (i, stop) in picker.stops.iter().enumerate() {
                    ui.label(format!("{}. {stop}", i + 1));
                }
                ui.add_space(4.0);
                ui.label("Press a number to ride. Esc cancels.");
            });
        return;
    }
    let mut y = 60.0;
    if let Some(block) = &hud.block {
        label(ctx, block, y, Color32::from_rgb(240, 120, 90));
        y += 22.0;
    }
    if let Some(status) = &hud.status {
        label(ctx, status, y, Color32::from_rgb(230, 225, 205));
    }
}

fn label(ctx: &egui::Context, text: &str, y: f32, color: Color32) {
    let screen = ctx.content_rect();
    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::unique("train_hud_text"),
    ));
    painter.text(
        screen.center_top() + egui::vec2(0.0, y),
        Align2::CENTER_TOP,
        text,
        FontId::proportional(16.0),
        color,
    );
}
