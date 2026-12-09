//! Shared styling, cards, swatches, and quantity steppers for camp and gunsmith shop screens.

pub mod mine_shop;
pub use mine_shop::{
    MineShopAction, MineShopBuyRow, MineShopOreRow, MineShopUiState, MineShopView, draw_mine_shop,
};

use engine::egui::{self, Color32, CornerRadius, Frame, Margin, RichText, Sense, Stroke, vec2};

use crate::camp_ui::CampUiState;
use crate::menus::theme;

pub(crate) const COL_HEADER: Color32 = Color32::from_rgb(204, 217, 230);
pub(crate) const CASH_GOLD: Color32 = Color32::from_rgb(255, 230, 102);
pub(crate) const SCRAP_GOLD: Color32 = Color32::from_rgb(235, 200, 108);

pub(crate) const CAMP_ROW_BG: Color32 = Color32::from_rgb(28, 30, 34);
const CAMP_ROW_SELECTED_BG: Color32 = Color32::from_rgb(38, 44, 48);
const CAMP_ROW_BORDER: Color32 = Color32::from_rgb(50, 54, 60);
const CAMP_ROW_SELECTED_BORDER: Color32 = Color32::from_rgb(143, 194, 74);
pub(crate) const CAMP_DISABLED_TEXT: Color32 = Color32::from_rgb(140, 140, 145);
const CAMP_AMOUNT_LABEL: Color32 = Color32::from_rgb(200, 200, 200);

pub(crate) const GUNSMITH_SELECTED_BG: Color32 = Color32::from_rgb(36, 42, 46);
pub(crate) const DEFAULT_SWATCH: Color32 = Color32::from_rgb(100, 108, 118);

/// Parses a `#RRGGBB` hex string, returning `fallback` if malformed.
pub(crate) fn parse_hex_color(hex: &str, fallback: Color32) -> Color32 {
    let s = hex.trim_start_matches('#');
    if s.len() == 6
        && let Ok(r) = u8::from_str_radix(&s[0..2], 16)
        && let Ok(g) = u8::from_str_radix(&s[2..4], 16)
        && let Ok(b) = u8::from_str_radix(&s[4..6], 16)
    {
        Color32::from_rgb(r, g, b)
    } else {
        fallback
    }
}

/// Standard selectable row card used by camp Bank, Trader, and Guild Shop screens.
pub(crate) fn camp_row_frame(selected: bool, bg: Color32) -> Frame {
    Frame::NONE
        .fill(if selected { CAMP_ROW_SELECTED_BG } else { bg })
        .inner_margin(Margin::same(8))
        .corner_radius(CornerRadius::same(6))
        .stroke(Stroke::new(
            1.0,
            if selected {
                CAMP_ROW_SELECTED_BORDER
            } else {
                CAMP_ROW_BORDER
            },
        ))
}

/// Standard bordered card frame used across the Gunsmith tabs.
pub(crate) fn gunsmith_card_frame(fill: Color32, border: Color32, pad: i8, radius: u8) -> Frame {
    Frame::NONE
        .fill(fill)
        .inner_margin(Margin::same(pad))
        .corner_radius(CornerRadius::same(radius))
        .stroke(Stroke::new(1.0, border))
}

/// Draws a camp column heading with consistent spacing.
pub(crate) fn draw_column_header(ui: &mut egui::Ui, title: &str) {
    ui.label(RichText::new(title).size(16.0).color(COL_HEADER).strong());
    ui.add_space(6.0);
}

/// Draws a rounded square item colour swatch.
pub(crate) fn draw_color_swatch(ui: &mut egui::Ui, size: f32, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(4), color);
}

/// Draws a centered muted message when a Gunsmith tab has no items to show.
pub(crate) fn draw_empty_state(ui: &mut egui::Ui, top_space: f32, text: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(top_space);
        ui.label(RichText::new(text).size(15.0).color(theme::TEXT_MUTED));
    });
}

/// Matches a `"{prefix}{slot_idx}_{item_id}"` row key without allocating a `String` every frame.
pub(crate) fn matches_slot_key(
    selected: Option<&str>,
    prefix: &str,
    slot_idx: usize,
    item_id: &str,
) -> bool {
    let Some(rest) = selected.and_then(|s| s.strip_prefix(prefix)) else {
        return false;
    };
    let Some((idx_str, id_str)) = rest.split_once('_') else {
        return false;
    };
    id_str == item_id && idx_str.parse::<usize>().ok() == Some(slot_idx)
}

/// Draws the camp `Amount: [-] count [+] [verb count]` stepper row. Returns true if confirmed.
pub(crate) fn draw_camp_stepper(
    ui: &mut egui::Ui,
    state: &mut CampUiState,
    max: u32,
    verb: &str,
) -> bool {
    let mut confirmed = false;
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new("Amount:").size(13.0).color(CAMP_AMOUNT_LABEL));
        if ui.button("-").clicked() {
            state.step_down();
        }
        ui.label(RichText::new(state.count().to_string()).size(14.0).strong());
        if ui.button("+").clicked() {
            state.step_up(max);
        }
        // new: DECISIONS 2026-11-29 (confirm only when an amount is possible)
        if ui
            .add_enabled(state.count() > 0, egui::Button::new(format!("{verb} {}", state.count())))
            .clicked()
        {
            confirmed = true;
        }
    });
    confirmed
}
