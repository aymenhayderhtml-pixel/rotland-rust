//! Left-hand weapon list for the Upgrade tab.

use engine::egui::{self, Color32, RichText, ScrollArea, Sense, vec2};

use crate::hud::IconCache;
use crate::menus::theme;
use crate::shop_ui;

use super::super::screen::{GunsmithLayout, GunsmithUiState};
use super::super::{GunsmithView, draw_item_icon};

pub(super) fn draw_weapon_picker(
    ui: &mut egui::Ui,
    state: &mut GunsmithUiState,
    view: &GunsmithView,
    selected_slot: usize,
    layout: &GunsmithLayout,
    mut icons: Option<&mut IconCache>,
) {
    ui.allocate_ui_with_layout(
        vec2(layout.upgrade_left_width, layout.body_height),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_width(layout.upgrade_left_width);
            ui.set_max_width(layout.upgrade_left_width);
            ui.label(
                RichText::new("Your weapons")
                    .size(14.5)
                    .color(theme::TEXT_PRIMARY)
                    .strong(),
            );
            ui.add_space(4.0);
            ScrollArea::vertical()
                .id_salt("gunsmith_upgrade_weapons")
                .max_height((layout.body_height - 26.0).max(100.0))
                .show(ui, |ui| {
                    let row_w = (layout.upgrade_left_width - 28.0).max(120.0);
                    for weapon in &view.upgrade_weapons {
                        let is_sel = weapon.slot == selected_slot;
                        let fitted = weapon.slots.iter().filter(|s| s.fitted_mod.is_some()).count();
                        let pct = (weapon.condition.clamp(0.0, 1.0) * 100.0).round() as u32;
                        let fill = if is_sel {
                            Color32::from_rgb(38, 44, 48)
                        } else {
                            theme::CARD_BG
                        };
                        let border = if is_sel { theme::ACCENT } else { theme::BORDER };
                        let resp = shop_ui::gunsmith_card_frame(fill, border, 7, 6).show(ui, |ui| {
                            ui.set_width(row_w);
                            ui.horizontal(|ui| {
                                draw_item_icon(
                                    ui,
                                    icons.as_deref_mut(),
                                    &weapon.item_id,
                                    &weapon.name,
                                    &weapon.color_hex,
                                    vec2(30.0, 30.0),
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(
                                        RichText::new(&weapon.name)
                                            .size(13.5)
                                            .color(theme::TEXT_PRIMARY)
                                            .strong(),
                                    );
                                    ui.label(
                                        RichText::new(format!("{fitted}/5 mods · {pct}%"))
                                            .size(11.5)
                                            .color(theme::TEXT_MUTED),
                                    );
                                });
                            });
                        });
                        if resp.response.interact(Sense::click()).clicked() {
                            state.select_upgrade_weapon(weapon.slot);
                        }
                        ui.add_space(4.0);
                    }
                });
        },
    );
}
