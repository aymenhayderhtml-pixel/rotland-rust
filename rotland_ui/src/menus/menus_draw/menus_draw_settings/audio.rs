//! Settings · Audio tab.

use engine::egui::{self};

use super::row::setting_row;
use crate::menus::Menus;

pub(super) fn draw_audio_tab(menus: &mut Menus, ui: &mut egui::Ui, row_w: f32, scale: f32) -> bool {
    let mut changed = false;

    setting_row(
        ui,
        row_w,
        scale,
        "Master volume",
        Some("Overall level for all game audio channels."),
        |ui| {
            if ui
                .add(
                    egui::Slider::new(&mut menus.settings.master_volume, 0.0..=1.0)
                        .step_by(0.05)
                        .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                )
                .changed()
            {
                changed = true;
            }
        },
    );

    setting_row(ui, row_w, scale, "Music and ambience", None, |ui| {
        if ui
            .add(
                egui::Slider::new(&mut menus.settings.music_volume, 0.0..=1.0)
                    .step_by(0.05)
                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
            )
            .changed()
        {
            changed = true;
        }
    });

    setting_row(ui, row_w, scale, "Sound effects", None, |ui| {
        if ui
            .add(
                egui::Slider::new(&mut menus.settings.sfx_volume, 0.0..=1.0)
                    .step_by(0.05)
                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
            )
            .changed()
        {
            changed = true;
        }
    });

    changed
}
