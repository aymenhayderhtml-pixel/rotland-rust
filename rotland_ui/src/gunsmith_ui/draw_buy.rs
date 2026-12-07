//! Buy tab for the Gunsmith screen: icon grid, scrap prices, camp tier locks, and buy stepper.

use engine::egui::{self, RichText, ScrollArea, vec2};

use crate::hud::IconCache;
use crate::menus::theme;
use crate::shop_ui;

use super::action::GunsmithAction;
use super::screen::{GunsmithLayout, GunsmithUiState};
use super::{GunsmithBuyItem, GunsmithView, draw_item_icon, draw_scrap_badge};

mod card;
use card::draw_buy_card;

/// Draws the Buy tab grid and bottom selection bar.
pub fn draw_buy(
    ui: &mut egui::Ui,
    state: &mut GunsmithUiState,
    view: &GunsmithView,
    layout: &GunsmithLayout,
    mut icons: Option<&mut IconCache>,
) -> Option<GunsmithAction> {
    if view.buy_items.is_empty() {
        shop_ui::draw_empty_state(ui, 40.0, "No items in stock right now.");
        return None;
    }

    let mut action = None;
    let has_selection = state
        .selected_buy
        .as_deref()
        .is_some_and(|id| view.buy_items.iter().any(|it| it.item_id == id));
    let bar_h = if has_selection { 62.0 } else { 0.0 };
    let scroll_h = (layout.body_height - bar_h - 8.0).max(120.0);

    ScrollArea::vertical()
        .id_salt("gunsmith_buy_scroll")
        .max_height(scroll_h)
        .show(ui, |ui| {
            let cols = layout.buy_columns.max(1);
            for row_items in view.buy_items.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = vec2(layout.buy_gap, layout.buy_gap);
                    for item in row_items {
                        ui.allocate_ui_with_layout(
                            vec2(layout.buy_card_width, 120.0),
                            egui::Layout::top_down(egui::Align::Min),
                            |ui| {
                                ui.set_width(layout.buy_card_width);
                                ui.set_max_width(layout.buy_card_width);
                                if let Some(act) = draw_buy_card(
                                    ui,
                                    item,
                                    state,
                                    view.scrap_count,
                                    layout.buy_card_width,
                                    icons.as_deref_mut(),
                                ) {
                                    action = Some(act);
                                }
                            },
                        );
                    }
                });
                ui.add_space(layout.buy_gap);
            }
        });

    let selected_item = state
        .selected_buy
        .as_deref()
        .and_then(|id| view.buy_items.iter().find(|it| it.item_id == id));
    if let Some(item) = selected_item {
        ui.add_space(4.0);
        if let Some(act) =
            draw_selected_bar(ui, state, item, view.scrap_count, layout.inner_width, icons)
        {
            action = Some(act);
        }
    }

    action
}

fn draw_selected_bar(
    ui: &mut egui::Ui,
    state: &mut GunsmithUiState,
    item: &GunsmithBuyItem,
    player_scrap: u32,
    inner_width: f32,
    mut icons: Option<&mut IconCache>,
) -> Option<GunsmithAction> {
    let mut action = None;
    let max_afford = player_scrap.checked_div(item.price_scrap).unwrap_or(item.stock);
    let max_qty = item.stock.min(max_afford);
    state.clamp_buy(max_qty);

    shop_ui::gunsmith_card_frame(theme::CARD_EMPTY_BG, theme::BORDER, 8, 6).show(ui, |ui| {
        let bar_w = (inner_width - 16.0).max(200.0);
        ui.set_width(bar_w);
        ui.set_max_width(bar_w);
        ui.horizontal(|ui| {
            draw_item_icon(
                ui,
                icons.as_deref_mut(),
                &item.item_id,
                &item.name,
                &item.color_hex,
                vec2(28.0, 28.0),
            );
            ui.label(RichText::new(&item.name).size(14.0).strong());
            if !item.summary.is_empty() {
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("· {}", item.summary))
                            .size(12.5)
                            .color(theme::TEXT_MUTED),
                    )
                    .truncate(),
                );
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let count = state.buy_count;
                let total_cost = item.price_scrap.saturating_mul(count);
                let can_buy = count > 0
                    && item.locked_camp_tier.is_none()
                    && item.blocker_reason.is_none()
                    && player_scrap >= total_cost;

                if ui
                    .add_enabled(can_buy, egui::Button::new(format!("Buy {count}")))
                    .clicked()
                {
                    action = Some(GunsmithAction::Buy {
                        item_id: item.item_id.clone(),
                        count,
                    });
                }
                draw_scrap_badge(ui, icons, total_cost, 13.5, shop_ui::SCRAP_GOLD);
                if ui.button("+").clicked() {
                    state.step_up_buy(max_qty);
                }
                ui.label(RichText::new(count.to_string()).size(14.0).strong());
                if ui.button("-").clicked() {
                    state.step_down_buy();
                }
            });
        });
    });

    action
}
