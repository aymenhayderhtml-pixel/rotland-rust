//! Settings · Video tab.

use engine::egui::{self};

use super::row::setting_row;
use crate::graphics_presets::{self, Preset};
use crate::menus::Menus;
use crate::settings::{MAX_FOV, MAX_RENDER_SCALE, MIN_FOV, MIN_RENDER_SCALE};

pub(super) fn draw_video_tab(menus: &mut Menus, ui: &mut egui::Ui, row_w: f32, scale: f32) -> bool {
    let mut changed = false;

    changed |= draw_graphics_row(menus, ui, row_w, scale);
    changed |= draw_fov_row(menus, ui, row_w, scale);
    changed |= draw_render_scale_row(menus, ui, row_w, scale);
    changed |= draw_vsync_row(menus, ui, row_w, scale);
    changed |= draw_smooth_edges_row(menus, ui, row_w, scale);
    changed |= draw_gore_row(menus, ui, row_w, scale);

    changed
}

fn draw_graphics_row(menus: &mut Menus, ui: &mut egui::Ui, row_w: f32, scale: f32) -> bool {
    let mut changed = false;
    setting_row(
        ui,
        row_w,
        scale,
        "Graphics",
        Some("Balances shadow, foliage, and draw-distance detail."),
        |ui| {
            let presets = ["Low", "Medium", "High"];
            let order = [Preset::Low, Preset::Medium, Preset::High];
            let mut cur_idx = match Preset::parse(&menus.settings.graphics_preset) {
                Some(Preset::Low) => 0,
                Some(Preset::Medium) => 1,
                Some(Preset::High) | None => 2,
            };
            let prev_idx = cur_idx;
            egui::ComboBox::from_id_salt("graphics_preset")
                .width(160.0 * scale)
                .selected_text(presets[cur_idx])
                .show_ui(ui, |ui| {
                    for (i, name) in presets.iter().enumerate() {
                        ui.selectable_value(&mut cur_idx, i, *name);
                    }
                });
            if cur_idx != prev_idx {
                let picked = order[cur_idx];
                menus.settings.graphics_preset = picked.key().to_string();
                menus.settings.apply_preset(picked, graphics_presets::cached());
                changed = true;
            }
        },
    );
    changed
}

fn draw_fov_row(menus: &mut Menus, ui: &mut egui::Ui, row_w: f32, scale: f32) -> bool {
    let mut changed = false;
    setting_row(
        ui,
        row_w,
        scale,
        "Field of view",
        Some("Wider angles show more of the world around you."),
        |ui| {
            if ui
                .add(
                    egui::Slider::new(&mut menus.settings.field_of_view, MIN_FOV..=MAX_FOV)
                        .step_by(1.0)
                        .custom_formatter(|v, _| format!("{v:.0}°")),
                )
                .changed()
            {
                changed = true;
            }
        },
    );
    changed
}

fn draw_render_scale_row(menus: &mut Menus, ui: &mut egui::Ui, row_w: f32, scale: f32) -> bool {
    let mut changed = false;
    setting_row(
        ui,
        row_w,
        scale,
        "Render scale",
        Some("Lower values boost frame rate while keeping menus crisp."),
        |ui| {
            if ui
                .add(
                    egui::Slider::new(
                        &mut menus.settings.render_scale,
                        MIN_RENDER_SCALE..=MAX_RENDER_SCALE,
                    )
                    .step_by(0.05)
                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                )
                .changed()
            {
                changed = true;
            }
        },
    );
    changed
}

fn draw_vsync_row(menus: &mut Menus, ui: &mut egui::Ui, row_w: f32, scale: f32) -> bool {
    let mut changed = false;
    setting_row(
        ui,
        row_w,
        scale,
        "V-Sync",
        Some("Syncs frame rate to your display to prevent tearing."),
        |ui| {
            if ui.checkbox(&mut menus.settings.vsync, "").changed() {
                changed = true;
            }
        },
    );
    changed
}

fn draw_smooth_edges_row(menus: &mut Menus, ui: &mut egui::Ui, row_w: f32, scale: f32) -> bool {
    let mut changed = false;
    setting_row(
        ui,
        row_w,
        scale,
        "Smooth edges",
        Some("Softens jagged edges on objects. Costs a little speed."),
        |ui| {
            if ui.checkbox(&mut menus.settings.fxaa, "").changed() {
                changed = true;
            }
        },
    );
    changed
}

fn draw_gore_row(menus: &mut Menus, ui: &mut egui::Ui, row_w: f32, scale: f32) -> bool {
    let mut changed = false;
    setting_row(
        ui,
        row_w,
        scale,
        "Gore",
        Some("Normal: wounds, and strong hits can take an arm or the head. Low: wounds only."),
        |ui| {
            let mut normal = menus.settings.gore_limbs();
            let before = normal;
            egui::ComboBox::from_id_salt("gore_level")
                .width(160.0 * scale)
                .selected_text(if normal { "Normal" } else { "Low" })
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut normal, true, "Normal");
                    ui.selectable_value(&mut normal, false, "Low");
                });
            if normal != before {
                menus.settings.gore = if normal { "normal" } else { "low" }.to_string();
                changed = true;
            }
        },
    );
    changed
}
