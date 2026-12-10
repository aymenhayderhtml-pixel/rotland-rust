//! Save Slot card drawing (child of `menus_draw_slots`).

use engine::egui::{self, Align, Color32, Frame, Layout, RichText, Stroke, TextWrapMode, vec2};

use crate::menus::theme::{self, ButtonTone};
use crate::menus::{MenuAction, Menus, Screen, SlotState, SlotSummary};

use super::{card_saved_date, format_play_time};

pub(super) fn draw_slot_card(
    menus: &mut Menus,
    ui: &mut egui::Ui,
    slot_num: u8,
    summary: &SlotSummary,
    card_w: f32,
    scale: f32,
) -> Option<MenuAction> {
    let mut action = None;
    let card_pad = 16.0 * scale; // new: DECISIONS 2026-11-21
    let inner_w = card_w - card_pad * 2.0;
    let card_h = 256.0 * scale; // new: DECISIONS 2026-11-21

    let (bg, border, badge_label, badge_color) = match summary.state {
        SlotState::Filled => (theme::CARD_BG, theme::BORDER, "ACTIVE", theme::SAFE),
        SlotState::Empty => (
            theme::CARD_EMPTY_BG,
            Color32::from_rgba_unmultiplied(60, 65, 71, 130), // new: DECISIONS 2026-11-21
            "EMPTY",
            theme::TEXT_MUTED,
        ),
        SlotState::Damaged => (theme::CARD_BG, theme::DANGER, "DAMAGED", theme::DANGER_HOVER),
    };

    Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(theme::radius(theme::CORNER_PANEL, scale))
        .inner_margin(theme::margin(16.0, scale))
        .show(ui, |ui| {
            ui.set_width(inner_w);
            ui.set_min_height(card_h - card_pad * 2.0);
            ui.vertical(|ui| {
                draw_card_header(ui, inner_w, slot_num, badge_label, badge_color, scale);

                ui.add_space(10.0 * scale);
                theme::paint_divider(ui, inner_w, scale);
                ui.add_space(12.0 * scale);

                let btn_h = theme::BTN_HEIGHT_COMPACT * scale;
                match summary.state {
                    SlotState::Filled => {
                        draw_filled_card(
                            ui, menus, slot_num, summary, inner_w, btn_h, scale, &mut action,
                        );
                    }
                    SlotState::Empty => {
                        draw_empty_card(ui, menus, slot_num, inner_w, btn_h, scale);
                    }
                    SlotState::Damaged => {
                        draw_damaged_card(ui, menus, slot_num, inner_w, btn_h, scale);
                    }
                }
            });
        });

    action
}

fn draw_card_header(
    ui: &mut egui::Ui,
    inner_w: f32,
    slot_num: u8,
    badge_label: &str,
    badge_color: Color32,
    scale: f32,
) {
    // Card header: Slot number left, state badge right
    ui.horizontal(|ui| {
        ui.set_width(inner_w);
        ui.add(
            egui::Label::new(
                RichText::new(format!("SLOT 0{slot_num}"))
                    .size(theme::FONT_SUBHEADING * scale)
                    .color(theme::TEXT_PRIMARY)
                    .strong(),
            )
            .wrap_mode(TextWrapMode::Extend),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            theme::status_badge(ui, badge_label, badge_color, scale);
        });
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_filled_card(
    ui: &mut egui::Ui,
    menus: &mut Menus,
    slot_num: u8,
    summary: &SlotSummary,
    inner_w: f32,
    btn_h: f32,
    scale: f32,
    action: &mut Option<MenuAction>,
) {
    ui.add(
        egui::Label::new(
            RichText::new(format!("Day {}", summary.day))
                .size(23.0 * scale) // new: DECISIONS 2026-11-21
                .color(theme::TEXT_PRIMARY)
                .strong(),
        )
        .wrap_mode(TextWrapMode::Truncate),
    );
    ui.add_space(10.0 * scale);

    let play_time = format_play_time(summary.play_time_s);
    let diff = if summary.difficulty.is_empty() {
        "Normal"
    } else {
        &summary.difficulty
    };
    let saved = card_saved_date(&summary.saved_at);

    meta_row(ui, inner_w, scale, "Playtime", &play_time);
    meta_row(ui, inner_w, scale, "Difficulty", diff);
    meta_row(ui, inner_w, scale, "Saved", &saved);

    ui.add_space(16.0 * scale);
    if theme::menu_button(
        ui,
        "Continue",
        vec2(inner_w, btn_h),
        scale,
        ButtonTone::Safe,
        true,
    )
    .clicked()
    {
        *action = Some(MenuAction::Continue { slot: slot_num });
    }
    ui.add_space(6.0 * scale);
    if theme::menu_button(
        ui,
        "Delete",
        vec2(inner_w, btn_h - 4.0 * scale),
        scale,
        ButtonTone::Danger,
        true,
    )
    .clicked()
    {
        menus.request_delete_slot(slot_num);
    }
}

fn draw_empty_card(
    ui: &mut egui::Ui,
    menus: &mut Menus,
    slot_num: u8,
    inner_w: f32,
    btn_h: f32,
    scale: f32,
) {
    ui.add_space(22.0 * scale);
    ui.add(
        egui::Label::new(
            RichText::new("Empty Slot")
                .size(theme::FONT_SUBHEADING * scale)
                .color(theme::TEXT_MUTED)
                .strong(),
        )
        .wrap_mode(TextWrapMode::Truncate),
    );
    ui.add_space(6.0 * scale);
    ui.add(
        egui::Label::new(
            RichText::new("No saved world here yet.")
                .size(theme::FONT_HELP * scale)
                .color(theme::TEXT_MUTED),
        )
        .wrap_mode(TextWrapMode::Truncate),
    );
    ui.add_space(56.0 * scale);
    if theme::menu_button(
        ui,
        "New game",
        vec2(inner_w, btn_h),
        scale,
        ButtonTone::Primary,
        true,
    )
    .clicked()
    {
        menus.new_game.open(slot_num);
        menus.screen = Screen::NewGameSetup { slot: slot_num };
    }
}

fn draw_damaged_card(
    ui: &mut egui::Ui,
    menus: &mut Menus,
    slot_num: u8,
    inner_w: f32,
    btn_h: f32,
    scale: f32,
) {
    ui.add_space(22.0 * scale);
    ui.add(
        egui::Label::new(
            RichText::new("Damaged Save")
                .size(theme::FONT_SUBHEADING * scale)
                .color(theme::DANGER_HOVER)
                .strong(),
        )
        .wrap_mode(TextWrapMode::Truncate),
    );
    ui.add_space(6.0 * scale);
    ui.add(
        egui::Label::new(
            RichText::new("Delete to reuse this slot.")
                .size(theme::FONT_HELP * scale)
                .color(theme::TEXT_MUTED),
        )
        .wrap_mode(TextWrapMode::Truncate),
    );
    ui.add_space(56.0 * scale);
    if theme::menu_button(
        ui,
        "Delete",
        vec2(inner_w, btn_h),
        scale,
        ButtonTone::Danger,
        true,
    )
    .clicked()
    {
        menus.request_delete_slot(slot_num);
    }
}

fn meta_row(ui: &mut egui::Ui, width: f32, scale: f32, key: &str, value: &str) {
    ui.horizontal(|ui| {
        ui.set_width(width);
        ui.add(
            egui::Label::new(
                RichText::new(key)
                    .size(theme::FONT_HELP * scale)
                    .color(theme::TEXT_MUTED),
            )
            .wrap_mode(TextWrapMode::Extend),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.add(
                egui::Label::new(
                    RichText::new(value)
                        .size(theme::FONT_HELP * scale)
                        .color(theme::TEXT_PRIMARY),
                )
                .wrap_mode(TextWrapMode::Truncate),
            );
        });
    });
    ui.add_space(2.0 * scale);
}
