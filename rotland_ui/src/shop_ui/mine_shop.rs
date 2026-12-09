//! Mine entrance ore shop screen (MINE-6): sell mined ores, buy pickaxe and light.
//! Matches the camp / rooftop trader visual style.

use engine::egui::{
    self, Align2, Color32, CornerRadius, Frame, Id, Key, Margin, Order, Rect, RichText,
    ScrollArea, Sense, Stroke, Vec2, pos2, vec2,
};
use game::BuyBlocker;

use crate::hud::IconCache;
use crate::shop_ui;

const PANEL_WIDTH: f32 = 760.0;
const PANEL_MIN_HEIGHT: f32 = 560.0;
const STATUS_TEXT: Color32 = Color32::from_rgb(217, 242, 217);
const PANEL_BG: Color32 = Color32::from_rgb(23, 26, 31);
const PANEL_BORDER: Color32 = Color32::from_rgb(89, 97, 107);
const SUBTITLE_TEXT: Color32 = Color32::from_rgb(168, 174, 184);

/// Action produced by the mine shop screen; caller applies it to game state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MineShopAction {
    SellOre { item_id: String, count: u32 },
    SellAllOres,
    Buy { item_id: String, count: u32 },
    Close,
}

/// One ore row in the "Sell ores" column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MineShopOreRow {
    pub item_id: String,
    pub name: String,
    pub color_hex: String,
    pub price_each: i32,
    pub count_in_bag: u32,
}

/// One gear row in the "Buy" column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MineShopBuyRow {
    pub item_id: String,
    pub name: String,
    pub description: String,
    pub color_hex: String,
    pub price: i32,
    pub stock_qty: u32,
    pub blocker: Option<BuyBlocker>,
}

/// Read-only snapshot passed to [`draw_mine_shop`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MineShopView {
    pub title: String,
    pub player_dollars: i32,
    pub total_ore_units: u32,
    pub total_ore_dollars: i32,
    pub ores: Vec<MineShopOreRow>,
    pub buy_items: Vec<MineShopBuyRow>,
}

/// Persistent UI state for the mine shop screen.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MineShopUiState {
    pub status: String,
}

impl MineShopUiState {
    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status = msg.into();
    }

    pub fn status(&self) -> &str {
        &self.status
    }
}

/// Draws the centered mine entrance shop screen. Escape or Close returns `MineShopAction::Close`.
pub fn draw_mine_shop(
    ctx: &egui::Context,
    state: &mut MineShopUiState,
    view: &MineShopView,
    mut icons: Option<&mut IconCache>,
) -> Option<MineShopAction> {
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        return Some(MineShopAction::Close);
    }

    let screen_rect = ctx.content_rect();
    draw_backdrop(ctx, screen_rect);

    let mut action = None;
    egui::Area::new(Id::unique("mine_shop_content"))
        .anchor(Align2::CENTER_CENTER, vec2(0.0, 0.0))
        .order(Order::Foreground)
        .show(ctx, |ui| {
            Frame::NONE
                .fill(PANEL_BG)
                .inner_margin(Margin::same(14))
                .corner_radius(CornerRadius::same(8))
                .stroke(Stroke::new(2.0, PANEL_BORDER))
                .show(ui, |ui| {
                    ui.set_width(PANEL_WIDTH);
                    ui.set_min_height(PANEL_MIN_HEIGHT);

                    draw_header(ui, view);
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(10.0);

                    ui.columns(2, |columns| {
                        if let Some(act) =
                            draw_sell_column(&mut columns[0], view, icons.as_deref_mut())
                        {
                            action = Some(act);
                        }
                        if let Some(act) = draw_buy_column(&mut columns[1], view, icons) {
                            action = Some(act);
                        }
                    });

                    ui.add_space(8.0);
                    draw_status_line(ui, state);
                    ui.add_space(6.0);

                    if draw_footer(ui) {
                        action = Some(MineShopAction::Close);
                    }
                });
        });

    action
}

fn draw_backdrop(ctx: &egui::Context, screen_rect: Rect) {
    let bg_color = Color32::from_rgba_unmultiplied(0, 0, 0, 140);
    egui::Area::new(Id::unique("mine_shop_background"))
        .fixed_pos(screen_rect.min)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            ui.painter().rect_filled(screen_rect, 0.0, bg_color);
            ui.allocate_rect(screen_rect, Sense::click_and_drag());
        });
}

fn draw_header(ui: &mut egui::Ui, view: &MineShopView) {
    let title = if view.title.is_empty() {
        "Mine Shop"
    } else {
        &view.title
    };
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(22.0).color(Color32::WHITE).strong());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new(format!("Your dollars: ${}", view.player_dollars))
                    .size(18.0)
                    .color(shop_ui::CASH_GOLD)
                    .strong(),
            );
        });
    });
}

fn draw_sell_column(
    ui: &mut egui::Ui,
    view: &MineShopView,
    mut icons: Option<&mut IconCache>,
) -> Option<MineShopAction> {
    let mut action = None;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Sell ores")
                .size(16.0)
                .color(shop_ui::COL_HEADER)
                .strong(),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let label = if view.total_ore_units > 0 {
                format!("Sell all ores (+${})", view.total_ore_dollars)
            } else {
                "Sell all ores".to_string()
            };
            if ui
                .add_enabled(view.total_ore_units > 0, egui::Button::new(label))
                .clicked()
            {
                action = Some(MineShopAction::SellAllOres);
            }
        });
    });
    ui.add_space(6.0);

    ScrollArea::vertical()
        .id_salt("mine_shop_sell_scroll")
        .max_height(380.0)
        .show(ui, |ui| {
            if view.ores.is_empty() {
                ui.label(RichText::new("No ores configured.").color(Color32::GRAY));
                return;
            }
            for row in &view.ores {
                if let Some(act) = draw_ore_row(ui, row, icons.as_deref_mut()) {
                    action = Some(act);
                }
                ui.add_space(4.0);
            }
        });

    action
}

fn draw_ore_row(
    ui: &mut egui::Ui,
    row: &MineShopOreRow,
    icons: Option<&mut IconCache>,
) -> Option<MineShopAction> {
    let mut action = None;
    let has_any = row.count_in_bag > 0;
    shop_ui::camp_row_frame(false, shop_ui::CAMP_ROW_BG).show(ui, |ui| {
        ui.horizontal(|ui| {
            draw_icon_or_swatch(
                ui,
                icons,
                &row.item_id,
                &row.name,
                &row.color_hex,
                vec2(24.0, 24.0),
            );
            let text_color = if has_any {
                Color32::WHITE
            } else {
                shop_ui::CAMP_DISABLED_TEXT
            };
            let info = format!(
                "{} (${} ea)  x{}",
                row.name, row.price_each, row.count_in_bag
            );
            ui.label(RichText::new(info).size(14.0).color(text_color));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add_enabled(has_any, egui::Button::new("Sell all"))
                    .clicked()
                {
                    action = Some(MineShopAction::SellOre {
                        item_id: row.item_id.clone(),
                        count: row.count_in_bag,
                    });
                }
                if ui
                    .add_enabled(has_any, egui::Button::new("Sell 1"))
                    .clicked()
                {
                    action = Some(MineShopAction::SellOre {
                        item_id: row.item_id.clone(),
                        count: 1,
                    });
                }
            });
        });
    });
    action
}

fn draw_buy_column(
    ui: &mut egui::Ui,
    view: &MineShopView,
    mut icons: Option<&mut IconCache>,
) -> Option<MineShopAction> {
    let mut action = None;
    shop_ui::draw_column_header(ui, "Buy");

    ScrollArea::vertical()
        .id_salt("mine_shop_buy_scroll")
        .max_height(380.0)
        .show(ui, |ui| {
            if view.buy_items.is_empty() {
                ui.label(RichText::new("No gear stocked.").color(Color32::GRAY));
                return;
            }
            for row in &view.buy_items {
                if let Some(act) = draw_buy_row(ui, row, icons.as_deref_mut()) {
                    action = Some(act);
                }
                ui.add_space(4.0);
            }
        });

    action
}

fn draw_buy_row(
    ui: &mut egui::Ui,
    row: &MineShopBuyRow,
    icons: Option<&mut IconCache>,
) -> Option<MineShopAction> {
    let mut action = None;
    let can_buy = row.blocker.is_none() && row.stock_qty > 0;
    shop_ui::camp_row_frame(false, shop_ui::CAMP_ROW_BG).show(ui, |ui| {
        ui.horizontal(|ui| {
            draw_icon_or_swatch(
                ui,
                icons,
                &row.item_id,
                &row.name,
                &row.color_hex,
                vec2(24.0, 24.0),
            );
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let text_color = if can_buy {
                    Color32::WHITE
                } else {
                    shop_ui::CAMP_DISABLED_TEXT
                };
                let title = format!("{} (${})  x{}", row.name, row.price, row.stock_qty);
                let label = ui.label(RichText::new(title).size(14.0).color(text_color));
                if let Some(b) = row.blocker {
                    label.on_hover_text(b.to_string());
                }
                if !row.description.is_empty() {
                    ui.label(
                        RichText::new(&row.description)
                            .size(11.5)
                            .color(SUBTITLE_TEXT),
                    );
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let mut btn = ui.add_enabled(can_buy, egui::Button::new("Buy 1"));
                if let Some(b) = row.blocker {
                    btn = btn.on_hover_text(b.to_string());
                }
                if btn.clicked() {
                    action = Some(MineShopAction::Buy {
                        item_id: row.item_id.clone(),
                        count: 1,
                    });
                }
            });
        });
    });
    action
}

fn draw_icon_or_swatch(
    ui: &mut egui::Ui,
    icons: Option<&mut IconCache>,
    item_id: &str,
    name: &str,
    color_hex: &str,
    size: Vec2,
) {
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    if let Some(tid) = icons.and_then(|c| c.icon_or_label(ui.ctx(), Some(item_id), name)) {
        ui.painter().image(
            tid,
            rect,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        let swatch = shop_ui::parse_hex_color(color_hex, shop_ui::DEFAULT_SWATCH);
        ui.painter()
            .rect_filled(rect, CornerRadius::same(4), swatch);
    }
}

fn draw_status_line(ui: &mut egui::Ui, state: &MineShopUiState) {
    if !state.status().is_empty() {
        ui.label(
            RichText::new(state.status())
                .size(15.0)
                .color(STATUS_TEXT),
        );
    } else {
        ui.add_space(22.0);
    }
}

fn draw_footer(ui: &mut egui::Ui) -> bool {
    let mut close_clicked = false;
    ui.horizontal(|ui| {
        let close_btn = egui::Button::new(RichText::new("Close (Esc)").size(14.0))
            .min_size(vec2(100.0, 34.0));
        if ui.add(close_btn).clicked() {
            close_clicked = true;
        }
    });
    close_clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::egui::{Event, Key, Modifiers, RawInput};

    fn sample_view() -> MineShopView {
        MineShopView {
            title: "Mine Shop".to_string(),
            player_dollars: 120,
            total_ore_units: 3,
            total_ore_dollars: 53,
            ores: vec![
                MineShopOreRow {
                    item_id: "coal".to_string(),
                    name: "Coal".to_string(),
                    color_hex: "#2a2a2a".to_string(),
                    price_each: 4,
                    count_in_bag: 2,
                },
                MineShopOreRow {
                    item_id: "gold_ore".to_string(),
                    name: "Gold Ore".to_string(),
                    color_hex: "#d4af37".to_string(),
                    price_each: 45,
                    count_in_bag: 1,
                },
            ],
            buy_items: vec![
                MineShopBuyRow {
                    item_id: "pickaxe".to_string(),
                    name: "Pickaxe".to_string(),
                    description: "Mine ore rocks.".to_string(),
                    color_hex: "#5b5f66".to_string(),
                    price: 45,
                    stock_qty: 5,
                    blocker: None,
                },
                MineShopBuyRow {
                    item_id: "flashlight".to_string(),
                    name: "Flashlight".to_string(),
                    description: "Helps in the dark.".to_string(),
                    color_hex: "#e8d27a".to_string(),
                    price: 30,
                    stock_qty: 5,
                    blocker: None,
                },
            ],
        }
    }

    #[test]
    fn mine_shop_escape_returns_close() {
        let ctx = egui::Context::default();
        let mut state = MineShopUiState::default();
        let view = sample_view();
        let mut raw = RawInput::default();
        raw.events.push(Event::Key {
            key: Key::Escape,
            physical_key: Some(Key::Escape),
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        });
        let mut action = None;
        let mut out = ctx.run_pass(raw, |ctx| {
            action = draw_mine_shop(ctx, &mut state, &view, None);
        });
        out.textures_delta.clear();
        assert_eq!(action, Some(MineShopAction::Close));
    }

    #[test]
    fn mine_shop_renders_cleanly_with_no_action_by_default() {
        let ctx = egui::Context::default();
        let mut state = MineShopUiState::default();
        state.set_status("Sold 2 Coal (+$8)");
        let view = sample_view();
        let mut action = None;
        let mut out = ctx.run_pass(RawInput::default(), |ctx| {
            action = draw_mine_shop(ctx, &mut state, &view, None);
        });
        out.textures_delta.clear();
        assert_eq!(action, None);
        assert_eq!(state.status(), "Sold 2 Coal (+$8)");
    }
}
