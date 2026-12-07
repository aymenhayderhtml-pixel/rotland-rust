//! One buy card: item icon, name, stock line, summary, price and buy buttons.

use engine::egui::{self, Color32, RichText, vec2};

use crate::hud::IconCache;
use crate::menus::theme;
use crate::shop_ui;

use super::super::action::GunsmithAction;
use super::super::screen::GunsmithUiState;
use super::super::{GunsmithBuyItem, draw_item_icon, draw_scrap_badge};

pub(super) fn draw_buy_card(
    ui: &mut egui::Ui,
    item: &GunsmithBuyItem,
    state: &mut GunsmithUiState,
    player_scrap: u32,
    card_width: f32,
    mut icons: Option<&mut IconCache>,
) -> Option<GunsmithAction> {
    let mut action = None;
    let is_locked = item.locked_camp_tier.is_some();
    let sold_out = item.stock == 0;
    let cant_afford = player_scrap < item.price_scrap;
    let blocked = is_locked || sold_out || cant_afford || item.blocker_reason.is_some();
    let is_selected = state.selected_buy.as_deref() == Some(item.item_id.as_str());

    let (fill, border) = card_colors(is_locked, is_selected);

    let pad: i8 = 8;
    let inner_w = (card_width - f32::from(pad) * 2.0).max(80.0);

    let frame_resp = shop_ui::gunsmith_card_frame(fill, border, pad, 6).show(ui, |ui| {
        ui.set_width(inner_w);
        ui.set_max_width(inner_w);
        ui.set_min_height(102.0);
        ui.spacing_mut().item_spacing = vec2(6.0, 5.0);

        draw_card_header(ui, item, is_locked, blocked, icons.as_deref_mut(), inner_w);
        draw_card_summary(ui, item, is_locked);

        if let Some(act) =
            draw_card_actions(ui, item, icons, is_locked, cant_afford, blocked, player_scrap)
        {
            action = Some(act);
        }
    });

    if frame_resp.response.interact(egui::Sense::click()).clicked() && !is_locked {
        state.select_buy(&item.item_id);
    }

    action
}

/// Card background and border colours.
fn card_colors(is_locked: bool, is_selected: bool) -> (Color32, Color32) {
    let fill = if is_locked {
        Color32::from_rgb(20, 22, 25)
    } else if is_selected {
        shop_ui::GUNSMITH_SELECTED_BG
    } else {
        theme::CARD_BG
    };
    let border = if is_selected {
        theme::ACCENT
    } else if is_locked {
        Color32::from_rgb(45, 48, 54)
    } else {
        theme::BORDER
    };
    (fill, border)
}

/// Top row: item icon, name, category and stock / lock line.
fn draw_card_header(
    ui: &mut egui::Ui,
    item: &GunsmithBuyItem,
    is_locked: bool,
    blocked: bool,
    icons: Option<&mut IconCache>,
    inner_w: f32,
) {
    ui.horizontal(|ui| {
        draw_item_icon(
            ui,
            icons,
            &item.item_id,
            &item.name,
            &item.color_hex,
            vec2(40.0, 40.0),
        );
        ui.allocate_ui_with_layout(
            vec2((inner_w - 48.0).max(40.0), 42.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_max_width((inner_w - 48.0).max(40.0));
                ui.spacing_mut().item_spacing.y = 2.0;
                let name_color = if is_locked || blocked {
                    theme::TEXT_MUTED
                } else {
                    theme::TEXT_PRIMARY
                };
                ui.add(
                    egui::Label::new(
                        RichText::new(&item.name).size(14.0).color(name_color).strong(),
                    )
                    .truncate(),
                );
                ui.horizontal(|ui| {
                    if !item.category.is_empty() {
                        ui.label(
                            RichText::new(&item.category)
                                .size(11.0)
                                .color(theme::TEXT_DISABLED),
                        );
                    }
                    if let Some(tier) = item.locked_camp_tier {
                        ui.label(
                            RichText::new(format!("Camp tier {tier}"))
                                .size(11.0)
                                .color(theme::DANGER_HOVER)
                                .strong(),
                        );
                    } else if item.stock == 0 {
                        ui.label(RichText::new("Sold out").size(11.0).color(theme::DANGER_HOVER));
                    } else {
                        ui.label(
                            RichText::new(format!("x{}", item.stock))
                                .size(11.0)
                                .color(theme::TEXT_MUTED),
                        );
                    }
                });
            },
        );
    });
}

/// One-line item summary, when the item has one.
fn draw_card_summary(ui: &mut egui::Ui, item: &GunsmithBuyItem, is_locked: bool) {
    if !item.summary.is_empty() {
        ui.add(
            egui::Label::new(
                RichText::new(&item.summary)
                    .size(11.5)
                    .color(if is_locked {
                        theme::TEXT_DISABLED
                    } else {
                        theme::TEXT_MUTED
                    }),
            )
            .truncate(),
        );
    }
}

/// Bottom row: scrap price badge and the x5 / Buy buttons.
fn draw_card_actions(
    ui: &mut egui::Ui,
    item: &GunsmithBuyItem,
    icons: Option<&mut IconCache>,
    is_locked: bool,
    cant_afford: bool,
    blocked: bool,
    player_scrap: u32,
) -> Option<GunsmithAction> {
    let mut action = None;
    ui.horizontal(|ui| {
        let price_color = if is_locked {
            theme::TEXT_DISABLED
        } else if cant_afford {
            theme::DANGER_HOVER
        } else {
            shop_ui::SCRAP_GOLD
        };
        draw_scrap_badge(ui, icons, item.price_scrap, 13.5, price_color);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if let Some(tier) = item.locked_camp_tier {
                ui.add_enabled(false, egui::Button::new(format!("Camp tier {tier}")));
            } else {
                let can_buy = !blocked;
                if item.stock >= 5
                    && ui
                        .add_enabled(
                            can_buy && player_scrap >= item.price_scrap.saturating_mul(5),
                            egui::Button::new("x5"),
                        )
                        .clicked()
                {
                    action = Some(GunsmithAction::Buy {
                        item_id: item.item_id.clone(),
                        count: 5,
                    });
                }
                let mut btn = ui.add_enabled(can_buy, egui::Button::new("Buy"));
                if let Some(reason) = &item.blocker_reason {
                    btn = btn.on_hover_text(reason);
                } else if cant_afford {
                    btn = btn.on_hover_text("Not enough scrap metal");
                }
                if btn.clicked() {
                    action = Some(GunsmithAction::Buy {
                        item_id: item.item_id.clone(),
                        count: 1,
                    });
                }
            }
        });
    });
    action
}
