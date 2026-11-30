//! Guild shop section of the Guild screen (tier-gated inventory and purchasing).
use engine::egui::{self, Color32, CornerRadius, Frame, Margin, RichText, ScrollArea, Stroke};
use game::guild::GuildManager;
use crate::camp_ui::action::GuildCampAction;
use crate::camp_ui::draw::parse_hex_color;
use crate::camp_ui::state::CampUiState;
use crate::camp_ui::view::CampView;
use crate::shop_ui;
const GUILD_ROW_BG: Color32 = Color32::from_rgb(26, 28, 32);
/// Draws the Guild Shop column with available stock and locked higher tiers.
pub fn draw_shop_column(
    ui: &mut egui::Ui,
    guild: &GuildManager,
    state: &mut CampUiState,
    view: &CampView,
    max_height: f32,
) -> Option<GuildCampAction> {
    let mut action = None;
    let all_items = guild.shop().items();
    let player_tier = guild.shop_tier();
    let player_dollars = view.player_dollars();
    let has_available = all_items.iter().any(|i| i.tier <= player_tier);
    let has_locked = all_items.iter().any(|i| i.tier > player_tier);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Guild Shop").size(16.0).color(shop_ui::COL_HEADER).strong());
            ui.label(
                RichText::new(format!("(Tier {player_tier})"))
                    .size(13.0)
                    .color(Color32::from_rgb(143, 194, 74)),
            );
        });
        ui.add_space(4.0);
        ScrollArea::vertical()
            .id_salt("guild_shop_scroll")
            .max_height(max_height)
            .show(ui, |ui| {
                if !has_available {
                    ui.label(
                        RichText::new("No items in stock today.")
                            .size(12.0)
                            .color(Color32::from_rgb(150, 150, 150)),
                    );
                }
                for item in all_items.iter().filter(|i| i.tier <= player_tier) {
                    let def = view.item_def(&item.item_id);
                    let display_name = def.map(|d| d.name.as_str()).unwrap_or(&item.item_id);
                    let icon_color =
                        parse_hex_color(def.map(|d| d.color.as_str()).unwrap_or("#777777"));
                    let is_sold_out = item.stock == 0;
                    let can_buy = !is_sold_out && player_dollars >= item.price as i32;
                    let is_selected = state.selected_row() == Some(item.item_id.as_str());
                    shop_ui::camp_row_frame(is_selected, GUILD_ROW_BG).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            shop_ui::draw_color_swatch(ui, 20.0, icon_color);
                            if ui
                                .button(
                                    RichText::new(display_name)
                                        .size(13.0)
                                        .strong()
                                        .color(Color32::WHITE),
                                )
                                .clicked()
                            {
                                state.select_row(&item.item_id);
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("${}", item.price))
                                        .size(13.0)
                                        .color(shop_ui::CASH_GOLD)
                                        .strong(),
                                );
                            });
                        });
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!("Stock: {}/{}", item.stock, item.max_stock))
                                    .size(11.0)
                                    .color(if is_sold_out {
                                        Color32::from_rgb(214, 80, 70)
                                    } else {
                                        Color32::from_rgb(170, 170, 170)
                                    }),
                            );
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                // new: DECISIONS 2026-11-29 (Buy 5 must afford all five, not just one)
                                let five_price = item.price.saturating_mul(5) as i32;
                                if ui
                                    .add_enabled(
                                        can_buy && item.stock >= 5 && player_dollars >= five_price,
                                        egui::Button::new("Buy 5"),
                                    )
                                    .clicked()
                                {
                                    action = Some(GuildCampAction::BuyItem {
                                        item_id: item.item_id.clone(),
                                        count: 5,
                                    });
                                }
                                if ui.add_enabled(can_buy, egui::Button::new("Buy 1")).clicked() {
                                    action = Some(GuildCampAction::BuyItem {
                                        item_id: item.item_id.clone(),
                                        count: 1,
                                    });
                                }
                            });
                        });
                        if is_selected && can_buy {
                            let space = view
                                .inventory
                                .map(|bag| bag.max_add(&item.item_id))
                                .unwrap_or(item.stock);
                            state.clamp_buy(item.stock, player_dollars, item.price as i32, space);
                            ui.add_space(4.0);
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Count:")
                                        .size(12.0)
                                        .color(Color32::from_rgb(180, 180, 180)),
                                );
                                if ui.button("-").clicked() {
                                    state.step_down();
                                }
                                ui.label(RichText::new(state.count().to_string()).size(13.0).strong());
                                if ui.button("+").clicked() {
                                    state.step_up(item.stock);
                                }
                                let total_cost = state.count().saturating_mul(item.price) as i32;
                                let buy_btn = egui::Button::new(format!(
                                    "Buy {} (${})",
                                    state.count(),
                                    total_cost
                                ));
                                // new: DECISIONS 2026-11-29 (confirm only when an amount is possible)
                                if ui
                                    .add_enabled(state.count() > 0 && player_dollars >= total_cost, buy_btn)
                                    .clicked()
                                {
                                    action = Some(GuildCampAction::BuyItem {
                                        item_id: item.item_id.clone(),
                                        count: state.count(),
                                    });
                                }
                            });
                        }
                    });
                    ui.add_space(4.0);
                }
                if has_locked {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new("Higher Rank Stock")
                            .size(13.0)
                            .color(Color32::from_rgb(150, 150, 155))
                            .strong(),
                    );
                    ui.add_space(2.0);
                    for item in all_items.iter().filter(|i| i.tier > player_tier) {
                        let display_name = view
                            .item_def(&item.item_id)
                            .map(|d| d.name.as_str())
                            .unwrap_or(&item.item_id);
                        Frame::NONE
                            .fill(Color32::from_rgb(20, 22, 24))
                            .inner_margin(Margin::same(6))
                            .corner_radius(CornerRadius::same(4))
                            .stroke(Stroke::new(1.0, Color32::from_rgb(40, 42, 46)))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(display_name)
                                            .size(12.0)
                                            .color(Color32::from_rgb(120, 120, 120)),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                RichText::new(format!("Tier {}", item.tier))
                                                    .size(11.0)
                                                    .color(Color32::from_rgb(180, 110, 60)),
                                            );
                                        },
                                    );
                                });
                            });
                        ui.add_space(2.0);
                    }
                }
            });
    });
    action
}
