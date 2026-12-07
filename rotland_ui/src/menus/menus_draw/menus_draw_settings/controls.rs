//! Settings · Controls tab.

use engine::egui::{self};

use super::row::setting_row;
use crate::menus::Menus;
use crate::settings::{MAX_SENSITIVITY, MIN_SENSITIVITY};

pub(super) fn draw_controls_tab(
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
        "Mouse sensitivity",
        Some("Adjusts camera turn speed when looking around."),
        |ui| {
            if ui
                .add(
                    egui::Slider::new(
                        &mut menus.settings.mouse_sensitivity,
                        MIN_SENSITIVITY..=MAX_SENSITIVITY,
                    )
                    .step_by(0.1)
                    .custom_formatter(|v, _| format!("{v:.1}x")),
                )
                .changed()
            {
                changed = true;
            }
        },
    );

    setting_row(ui, row_w, scale, "Invert Y axis", None, |ui| {
        if ui.checkbox(&mut menus.settings.invert_y, "").changed() {
            changed = true;
        }
    });

    ui.add_space(10.0 * scale);
    if crate::keys_ui::draw_keys(ui, &mut menus.keys, &mut menus.keys_ui, menus.pressed_key) {
        menus.settings.key_bindings = menus.keys.overrides();
        changed = true;
    }

    changed
}
