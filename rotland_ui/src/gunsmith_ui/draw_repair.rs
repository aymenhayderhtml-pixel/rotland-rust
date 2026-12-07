//! Repair tab for the Gunsmith screen: condition bars, repair costs, and Repair all.

use engine::egui::{self, Color32, CornerRadius, Rect, RichText, ScrollArea, Sense, vec2};

use crate::hud::IconCache;
use crate::menus::theme::{self, ButtonTone};
use crate::shop_ui;

use super::action::GunsmithAction;
use super::screen::GunsmithLayout;
use super::{GunsmithRepairItem, GunsmithView, draw_item_icon, draw_scrap_badge};

/// Draws the Repair tab: "Repair all" bar and per-weapon condition & cost rows.
pub fn draw_repair(
    ui: &mut egui::Ui,
    view: &GunsmithView,
    layout: &GunsmithLayout,
    mut icons: Option<&mut IconCache>,
) -> Option<GunsmithAction> {
    let mut action = draw_repair_all_bar(ui, view, layout, icons.as_deref_mut());
    let scale = layout.scale;

    ui.add_space(6.0);

    if view.repair_items.is_empty() {
        shop_ui::draw_empty_state(ui, 36.0, "You have no weapons in your bag.");
        return action;
    }

    let scroll_h = (layout.body_height - 62.0).max(120.0);
    ScrollArea::vertical()
        .id_salt("gunsmith_repair_scroll")
        .max_height(scroll_h)
        .show(ui, |ui| {
            ui.set_width((layout.inner_width - 16.0).max(200.0));
            for item in &view.repair_items {
                if let Some(act) =
                    draw_repair_row(ui, item, view.scrap_count, scale, icons.as_deref_mut())
                {
                    action = Some(act);
                }
                ui.add_space(4.0);
            }
        });

    action
}

/// The "Repair all" bar with the worn count and total scrap cost.
fn draw_repair_all_bar(
    ui: &mut egui::Ui,
    view: &GunsmithView,
    layout: &GunsmithLayout,
    icons: Option<&mut IconCache>,
) -> Option<GunsmithAction> {
    let mut action = None;
    let scale = layout.scale;

    let (worn_count, total_cost) =
        view.repair_items
            .iter()
            .filter(|it| it.condition < 0.999)
            .fold((0usize, 0u32), |(n, sum), it| {
                (n + 1, sum + it.repair_cost_scrap)
            });
    let can_repair_all = worn_count > 0 && view.scrap_count >= total_cost;

    shop_ui::gunsmith_card_frame(theme::CARD_EMPTY_BG, theme::BORDER, 8, 6).show(ui, |ui| {
        ui.set_width((layout.inner_width - 16.0).max(200.0));
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if worn_count == 0 {
                    "All weapons are in full condition.".to_string()
                } else {
                    format!("{worn_count} worn weapon(s)")
                })
                .size(14.0 * scale)
                .color(theme::TEXT_PRIMARY),
            );

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn_w = (146.0 * scale).clamp(124.0, 200.0);
                let btn_h = (32.0 * scale).clamp(28.0, 40.0);
                let mut repair_all_btn = theme::menu_button(
                    ui,
                    "Repair all",
                    vec2(btn_w, btn_h),
                    scale,
                    if can_repair_all {
                        ButtonTone::Primary
                    } else {
                        ButtonTone::Default
                    },
                    can_repair_all,
                );
                if worn_count > 0 && view.scrap_count < total_cost {
                    repair_all_btn =
                        repair_all_btn.on_hover_text(format!("Need {total_cost} scrap metal"));
                }
                if can_repair_all && repair_all_btn.clicked() {
                    action = Some(GunsmithAction::RepairAll);
                }

                if worn_count > 0 {
                    draw_scrap_badge(
                        ui,
                        icons,
                        total_cost,
                        14.0 * scale,
                        if view.scrap_count >= total_cost {
                            shop_ui::SCRAP_GOLD
                        } else {
                            theme::DANGER_HOVER
                        },
                    );
                    ui.label(
                        RichText::new("Total:")
                            .size(13.0 * scale)
                            .color(theme::TEXT_MUTED),
                    );
                }
            });
        });
    });

    action
}

fn draw_repair_row(
    ui: &mut egui::Ui,
    item: &GunsmithRepairItem,
    player_scrap: u32,
    scale: f32,
    mut icons: Option<&mut IconCache>,
) -> Option<GunsmithAction> {
    let mut action = None;
    let cond = item.condition.clamp(0.0, 1.0);
    let needs_repair = cond < 0.999 && item.repair_cost_scrap > 0;
    let can_afford = player_scrap >= item.repair_cost_scrap;
    let can_repair = needs_repair && can_afford;

    let cond_color = if cond >= 0.6 {
        theme::SAFE
    } else if cond >= 0.25 {
        theme::ACCENT
    } else {
        theme::DANGER
    };
    let border = if item.is_broken {
        theme::DANGER
    } else {
        theme::BORDER
    };

    shop_ui::gunsmith_card_frame(theme::CARD_BG, border, 8, 6).show(ui, |ui| {
        ui.horizontal(|ui| {
            draw_repair_item_info(ui, item, &mut icons, cond, cond_color, scale);
            action = draw_repair_row_action(
                ui,
                item,
                can_afford,
                can_repair,
                needs_repair,
                icons,
            );
        });
    });

    action
}

/// One weapon's icon, name, broken badge and condition bar.
fn draw_repair_item_info(
    ui: &mut egui::Ui,
    item: &GunsmithRepairItem,
    icons: &mut Option<&mut IconCache>,
    cond: f32,
    cond_color: Color32,
    scale: f32,
) {
    draw_item_icon(
        ui,
        icons.as_deref_mut(),
        &item.item_id,
        &item.name,
        &item.color_hex,
        vec2(34.0, 34.0),
    );
    ui.add_space(4.0);

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(&item.name)
                    .size(14.5)
                    .color(theme::TEXT_PRIMARY)
                    .strong(),
            );
            if item.is_broken {
                theme::status_badge(ui, "BROKEN", theme::DANGER_HOVER, scale);
            }
        });
        ui.horizontal(|ui| {
            let (bar_rect, _) = ui.allocate_exact_size(vec2(180.0, 10.0), Sense::hover());
            ui.painter().rect_filled(
                bar_rect,
                CornerRadius::same(3),
                Color32::from_rgb(16, 18, 22),
            );
            let fill_w = (bar_rect.width() * cond)
                .max(if cond > 0.0 { 2.0 } else { 0.0 })
                .min(bar_rect.width());
            let fill_rect =
                Rect::from_min_size(bar_rect.min, vec2(fill_w, bar_rect.height()));
            ui.painter()
                .rect_filled(fill_rect, CornerRadius::same(3), cond_color);

            let pct = (cond * 100.0).round() as u32;
            ui.label(
                RichText::new(format!("{pct}%"))
                    .size(12.5)
                    .color(cond_color)
                    .strong(),
            );
        });
    });
}

/// One weapon's Repair button (or full-condition note) and scrap cost badge.
fn draw_repair_row_action(
    ui: &mut egui::Ui,
    item: &GunsmithRepairItem,
    can_afford: bool,
    can_repair: bool,
    needs_repair: bool,
    icons: Option<&mut IconCache>,
) -> Option<GunsmithAction> {
    let mut action = None;
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if !needs_repair {
            ui.add_enabled(false, egui::Button::new("Full condition"));
        } else {
            let mut btn = ui.add_enabled(can_repair, egui::Button::new("Repair"));
            if !can_afford {
                btn = btn.on_hover_text(format!(
                    "Need {} scrap metal",
                    item.repair_cost_scrap
                ));
            }
            if btn.clicked() {
                action = Some(GunsmithAction::Repair { slot: item.slot });
            }
            draw_scrap_badge(
                ui,
                icons,
                item.repair_cost_scrap,
                13.5,
                if can_afford {
                    shop_ui::SCRAP_GOLD
                } else {
                    theme::DANGER_HOVER
                },
            );
        }
    });
    action
}
