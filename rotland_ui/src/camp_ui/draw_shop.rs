//! egui 0.37 rendering for the Trader Shop screen.
use engine::egui::{self, Color32, RichText, ScrollArea};
use game::{BuyBlocker, buy_blocker, buy_price_now, sell_price, sell_price_now};
use crate::hub_ui::item_text::format_shop_row;
use crate::shop_ui;
use super::action::CampAction;
use super::state::CampUiState;
use super::view::CampView;
/// Draws the Trader Shop screen: Buy on the left, Sell on the right.
pub fn draw_shop(ui: &mut egui::Ui, state: &mut CampUiState, view: &CampView) -> Option<CampAction> {
    let mut action = None;
    ui.columns(2, |columns| {
        if let Some(act) = draw_buy_column(&mut columns[0], state, view) {
            action = Some(act);
        }
        if let Some(act) = draw_sell_column(&mut columns[1], state, view) {
            action = Some(act);
        }
    });
    action
}
fn draw_buy_column(
    ui: &mut egui::Ui,
    state: &mut CampUiState,
    view: &CampView,
) -> Option<CampAction> {
    let mut action = None;
    shop_ui::draw_column_header(ui, "For sale (buy)");
    // R95: an overrun trader town closes the shop (buy and sell greyed out, row text says Overrun)
    if view.trader_stock.is_some_and(|s| s.is_closed()) {
        ui.label("Overrun: this trader is closed.");
    }
    ScrollArea::vertical()
        .id_salt("shop_buy_scroll")
        .max_height(380.0)
        .show(ui, |ui| {
            let (Some(stock), Some(registry)) = (view.trader_stock, view.item_registry) else {
                ui.label("No trader stock available.");
                return;
            };
            for id in visible_trader_ids(stock.order(), view.trader_visible) {
                let qty = stock.qty(id);
                let def = registry.get(id);
                let name = def.map(|d| d.name.as_str()).unwrap_or(id);
                let price = def.map(|d| buy_price_now(stock, d, view.buy_rate())).unwrap_or(1);
                let icon_color =
                    super::draw::parse_hex_color(def.map(|d| d.color.as_str()).unwrap_or("#777777"));
                let blocker = if let (Some(wallet), Some(bag)) = (view.wallet, view.inventory) {
                    buy_blocker(wallet, bag, stock, id, view.buy_rate(), registry)
                } else if qty == 0 {
                    Some(BuyBlocker::SoldOut)
                } else if view.player_dollars() < price {
                    Some(BuyBlocker::NotEnoughDollars)
                } else {
                    None
                };
                let is_selected = state.selected_row() == Some(id.as_str());
                shop_ui::camp_row_frame(is_selected, shop_ui::CAMP_ROW_BG).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        shop_ui::draw_color_swatch(ui, 24.0, icon_color);
                        // The reason it can't be bought shows on hover, so it never runs into the buttons
                        let info_text = format_shop_row(name, price.max(0) as u32, qty);
                        let label = RichText::new(info_text).size(14.0).color(if blocker.is_some() {
                            shop_ui::CAMP_DISABLED_TEXT
                        } else {
                            Color32::WHITE
                        });
                        let mut row = ui.button(label);
                        if let Some(b) = blocker {
                            row = row.on_hover_text(b.to_string());
                        }
                        if row.clicked() {
                            state.select_row(id);
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let can_buy = blocker.is_none() && qty > 0;
                            // new: DECISIONS 2026-11-29 (Buy 5 must afford all five, not just one)
                            let five_price = price.saturating_mul(5);
                            if ui
                                .add_enabled(
                                    can_buy && qty >= 5 && view.player_dollars() >= five_price,
                                    egui::Button::new("Buy 5"),
                                )
                                .clicked()
                            {
                                action = Some(CampAction::Buy {
                                    item: id.clone(),
                                    count: 5,
                                });
                            }
                            if ui.add_enabled(can_buy, egui::Button::new("Buy 1")).clicked() {
                                action = Some(CampAction::Buy {
                                    item: id.clone(),
                                    count: 1,
                                });
                            }
                        });
                    });
                    if is_selected && blocker.is_none() {
                        let space = view
                            .inventory
                            .map(|b| b.max_add_with(id, registry))
                            .unwrap_or(qty);
                        state.clamp_buy(qty, view.player_dollars(), price, space);
                        if shop_ui::draw_camp_stepper(ui, state, qty, "Buy") {
                            action = Some(CampAction::Buy {
                                item: id.clone(),
                                count: state.count(),
                            });
                        }
                    }
                });
                ui.add_space(4.0);
            }
        });
    action
}
/// The stock kinds the camp trader lists: the first `visible` of its order (0 = list all).
pub fn visible_trader_ids(order: &[String], visible: usize) -> &[String] {
    if visible == 0 {
        order
    } else {
        &order[..visible.min(order.len())]
    }
}

fn draw_sell_column(
    ui: &mut egui::Ui,
    state: &mut CampUiState,
    view: &CampView,
) -> Option<CampAction> {
    let mut action = None;
    let closed = view.trader_stock.is_some_and(|s| s.is_closed());
    shop_ui::draw_column_header(ui, "Your bag (sell)");
    ScrollArea::vertical()
        .id_salt("shop_sell_scroll")
        .max_height(380.0)
        .show(ui, |ui| {
            let Some(bag) = view.inventory else {
                ui.label("Backpack unavailable.");
                return;
            };
            let mut empty = true;
            for (slot_idx, stack_opt) in bag.slots().iter().enumerate() {
                let Some(stack) = stack_opt else { continue };
                empty = false;
                let item_id = &stack.item_id;
                let def = view.item_def(item_id);
                let name = def.map(|d| d.name.as_str()).unwrap_or(item_id);
                let price = def
                    .map(|d| match view.trader_stock {
                        Some(stock) => sell_price_now(stock, d, view.sell_rate()),
                        None => sell_price(d, view.sell_rate()),
                    })
                    .unwrap_or(1);
                let can_sell = !closed && price > 0;
                let icon_color =
                    super::draw::parse_hex_color(def.map(|d| d.color.as_str()).unwrap_or("#777777"));
                let is_selected =
                    shop_ui::matches_slot_key(state.selected_row(), "sell_", slot_idx, item_id);
                shop_ui::camp_row_frame(is_selected, shop_ui::CAMP_ROW_BG).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        shop_ui::draw_color_swatch(ui, 24.0, icon_color);
                        let info_text = format_shop_row(name, price.max(0) as u32, stack.count);
                        let row_text = RichText::new(info_text).size(14.0).color(if can_sell {
                            Color32::WHITE
                        } else {
                            shop_ui::CAMP_DISABLED_TEXT
                        });
                        let mut row = ui.button(row_text);
                        if closed {
                            row = row.on_hover_text("Overrun");
                        }
                        if row.clicked() {
                            state.select_row(format!("sell_{slot_idx}_{item_id}"));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add_enabled(can_sell && stack.count >= 5, egui::Button::new("Sell 5"))
                                .clicked()
                            {
                                action = Some(CampAction::Sell {
                                    item: item_id.clone(),
                                    count: 5.min(stack.count),
                                });
                            }
                            if ui
                                .add_enabled(can_sell, egui::Button::new("Sell 1"))
                                .clicked()
                            {
                                action = Some(CampAction::Sell {
                                    item: item_id.clone(),
                                    count: 1,
                                });
                            }
                        });
                    });
                    if is_selected && can_sell {
                        state.clamp_sell(stack.count);
                        if shop_ui::draw_camp_stepper(ui, state, stack.count, "Sell") {
                            action = Some(CampAction::Sell {
                                item: item_id.clone(),
                                count: state.count().min(stack.count),
                            });
                        }
                    }
                });
                ui.add_space(4.0);
            }
            if empty {
                ui.label(RichText::new("Backpack is empty.").color(Color32::GRAY));
            }
        });
    action
}
