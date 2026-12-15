//! egui drawing for the new game setup screen.

use engine::egui::{self, RichText, TextWrapMode, vec2};

use crate::menus::theme::{self, ButtonTone};
use crate::menus::{MenuAction, Menus, Screen};

const PROFESSION_COL: f32 = 250.0;
const TRAIT_COL: f32 = 300.0;
const SANDBOX_COL: f32 = 260.0;
// The column widths above and the slider ranges below are layout choices.
// new: DECISIONS 2026-12-10 (three readable columns on a 1080p screen; the
// zombie and loot ranges match data/difficulty.json minMultiplier..maxMultiplier)

/// Draws the setup screen and returns the start action when the player presses Start.
pub fn draw_setup(
    menus: &mut Menus,
    ui: &mut egui::Ui,
    slot: u8,
    scale: f32,
) -> Option<MenuAction> {
    menus.new_game.open(slot);
    let mut start = false;
    let panel_w = (PROFESSION_COL + TRAIT_COL + SANDBOX_COL + 40.0) * scale;
    let frame = theme::panel_frame(scale, theme::BORDER).show(ui, |ui| {
        ui.set_width(panel_w);
        ui.vertical(|ui| {
            draw_header(menus, ui, slot, scale);
            ui.add_space(10.0 * scale);
            theme::paint_divider(ui, panel_w, scale);
            ui.add_space(12.0 * scale);
            ui.horizontal_top(|ui| {
                profession_column(menus, ui, scale);
                ui.add_space(14.0 * scale);
                trait_column(menus, ui, scale);
                ui.add_space(14.0 * scale);
                sandbox_column(menus, ui, scale);
            });
            if !menus.new_game.boons.is_empty() {
                ui.add_space(10.0 * scale);
                theme::paint_divider(ui, panel_w, scale);
                ui.add_space(8.0 * scale);
                boon_picker(menus, ui, scale);
            }
            ui.add_space(12.0 * scale);
            theme::paint_divider(ui, panel_w, scale);
            ui.add_space(10.0 * scale);
            start = footer(menus, ui, scale);
        });
    });
    theme::paint_top_accent(ui, frame.response.rect, theme::ACCENT, scale);
    if start {
        let setup = menus.new_game.setup.clone();
        return Some(MenuAction::NewGame { slot, setup });
    }
    None
}

fn draw_header(menus: &Menus, ui: &mut egui::Ui, slot: u8, scale: f32) {
    ui.add(
        egui::Label::new(
            RichText::new("NEW SURVIVOR")
                .size(theme::FONT_HEADING * scale)
                .color(theme::TEXT_PRIMARY)
                .strong(),
        )
        .wrap_mode(TextWrapMode::Extend),
    );
    ui.add_space(2.0 * scale);
    ui.add(
        egui::Label::new(
            RichText::new(format!(
                "Slot 0{slot} · pick a past, up to {} traits and how the world treats you.",
                menus.new_game.max_traits()
            ))
            .size(theme::FONT_HELP * scale)
            .color(theme::TEXT_MUTED),
        )
        .wrap_mode(TextWrapMode::Extend),
    );
    if let Some(err) = &menus.new_game.error {
        ui.add(
            egui::Label::new(
                RichText::new(err)
                    .size(theme::FONT_HELP * scale)
                    .color(theme::DANGER_HOVER),
            )
            .wrap_mode(TextWrapMode::Wrap),
        );
    }
}

fn section_title(ui: &mut egui::Ui, text: &str, scale: f32) {
    ui.add(
        egui::Label::new(
            RichText::new(text)
                .size(theme::FONT_HELP * scale)
                .color(theme::ACCENT)
                .strong(),
        )
        .wrap_mode(TextWrapMode::Extend),
    );
    ui.add_space(4.0 * scale);
}

fn profession_column(menus: &mut Menus, ui: &mut egui::Ui, scale: f32) {
    let list = menus
        .new_game
        .professions
        .as_ref()
        .map(|d| d.professions.clone())
        .unwrap_or_default();
    ui.vertical(|ui| {
        ui.set_width(PROFESSION_COL * scale);
        section_title(ui, "PROFESSION", scale);
        for p in &list {
            let selected = menus.new_game.setup.profession == p.id;
            let tone = if selected {
                ButtonTone::Primary
            } else {
                ButtonTone::Default
            };
            let size = vec2(
                PROFESSION_COL * scale - 8.0 * scale,
                theme::BTN_HEIGHT_COMPACT * scale,
            );
            if theme::menu_button(ui, &p.name, size, scale, tone, true).clicked() {
                menus.new_game.setup.profession = p.id.clone();
            }
            if selected {
                ui.add_space(2.0 * scale);
                ui.add(
                    egui::Label::new(
                        RichText::new(&p.blurb)
                            .size(theme::FONT_HELP * scale)
                            .color(theme::TEXT_MUTED),
                    )
                    .wrap_mode(TextWrapMode::Wrap),
                );
            }
            ui.add_space(4.0 * scale);
        }
    });
}

fn trait_column(menus: &mut Menus, ui: &mut egui::Ui, scale: f32) {
    let list = menus
        .new_game
        .traits
        .as_ref()
        .map(|t| t.traits.clone())
        .unwrap_or_default();
    let points = menus.new_game.points_left();
    ui.vertical(|ui| {
        ui.set_width(TRAIT_COL * scale);
        section_title(ui, &format!("TRAITS · {points} POINTS LEFT"), scale);
        for t in &list {
            let mut on = menus.new_game.setup.has_trait(&t.id);
            let can = menus.new_game.can_toggle(&t.id);
            let cost = if t.cost >= 0 {
                format!("-{}", t.cost)
            } else {
                format!("+{}", -t.cost)
            };
            let text = RichText::new(format!("{}  ({cost})", t.name))
                .size(theme::FONT_BODY * scale)
                .color(theme::TEXT_PRIMARY);
            let resp = ui.add_enabled(can, egui::Checkbox::new(&mut on, text));
            if resp.changed() {
                menus.new_game.toggle_trait(&t.id);
            }
            if on {
                ui.add(
                    egui::Label::new(
                        RichText::new(&t.desc)
                            .size(theme::FONT_HELP * scale)
                            .color(theme::TEXT_MUTED),
                    )
                    .wrap_mode(TextWrapMode::Wrap),
                );
            }
        }
    });
}

/// One-of radio buttons for the legacy boons unlocked by past endings (V10 P3 RH).
fn boon_picker(menus: &mut Menus, ui: &mut egui::Ui, scale: f32) {
    section_title(ui, "LEGACY BOON · PICK ONE", scale);
    let mut picked = menus.new_game.picked_boon.clone();
    ui.horizontal_wrapped(|ui| {
        for b in &menus.new_game.boons {
            let on = picked.as_deref() == Some(b.id.as_str());
            let text = RichText::new(&b.label)
                .size(theme::FONT_BODY * scale)
                .color(theme::TEXT_PRIMARY);
            if ui.radio(on, text).clicked() {
                picked = Some(b.id.clone());
            }
        }
    });
    menus.new_game.picked_boon = picked;
}

fn sandbox_column(menus: &mut Menus, ui: &mut egui::Ui, scale: f32) {
    let presets = menus
        .new_game
        .difficulty
        .as_ref()
        .map(|d| d.presets.clone())
        .unwrap_or_default();
    let mut sandbox = menus.new_game.setup.sandbox.clone();
    let mut changed = false;
    ui.vertical(|ui| {
        ui.set_width(SANDBOX_COL * scale);
        section_title(ui, "SANDBOX", scale);
        ui.add(
            egui::Label::new(
                RichText::new("Difficulty preset")
                    .size(theme::FONT_HELP * scale)
                    .color(theme::TEXT_MUTED),
            )
            .wrap_mode(TextWrapMode::Extend),
        );
        for p in &presets {
            let selected = sandbox.difficulty == p.id;
            let tone = if selected {
                ButtonTone::Primary
            } else {
                ButtonTone::Default
            };
            let size = vec2(
                SANDBOX_COL * scale - 8.0 * scale,
                theme::BTN_HEIGHT_COMPACT * scale,
            );
            if theme::menu_button(ui, &p.name, size, scale, tone, true).clicked() {
                sandbox.difficulty = p.id.clone();
                changed = true;
            }
        }
        ui.add_space(6.0 * scale);
        changed |= slider(
            ui,
            "Zombie count",
            &mut sandbox.zombie_amount,
            0.5..=2.0,
            0.25,
            scale,
        );
        changed |= slider(ui, "Loot", &mut sandbox.loot_amount, 0.5..=2.0, 0.25, scale);
        changed |= slider(
            ui,
            "Day length",
            &mut sandbox.day_length_min,
            0.5..=4.0,
            0.25,
            scale,
        );
        ui.add_space(4.0 * scale);
        ui.add(
            egui::Label::new(
                RichText::new("Starting season")
                    .size(theme::FONT_HELP * scale)
                    .color(theme::TEXT_MUTED),
            )
            .wrap_mode(TextWrapMode::Extend),
        );
        egui::ComboBox::from_id_salt("new_game_season")
            .width(SANDBOX_COL * scale - 8.0 * scale)
            .selected_text(season_name(&sandbox.season))
            .show_ui(ui, |ui| {
                for s in ["spring", "summer", "autumn", "winter"] {
                    ui.selectable_value(&mut sandbox.season, s.to_string(), season_name(s));
                }
            });
    });
    if changed {
        menus.new_game.setup.sandbox = sandbox.clamped();
    }
}

fn slider(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    step: f32,
    scale: f32,
) -> bool {
    ui.add(
        egui::Label::new(
            RichText::new(label)
                .size(theme::FONT_HELP * scale)
                .color(theme::TEXT_MUTED),
        )
        .wrap_mode(TextWrapMode::Extend),
    );
    ui.add(egui::Slider::new(value, range).step_by(step as f64))
        .changed()
}

fn season_name(key: &str) -> &'static str {
    match key {
        "summer" => "Summer",
        "autumn" => "Autumn",
        "winter" => "Winter",
        _ => "Spring",
    }
}

fn footer(menus: &mut Menus, ui: &mut egui::Ui, scale: f32) -> bool {
    let mut start = false;
    let profession = menus
        .new_game
        .professions
        .as_ref()
        .and_then(|d| d.profession(&menus.new_game.setup.profession))
        .map(|p| p.name.clone())
        .unwrap_or_else(|| "No profession".to_string());
    let traits = menus.new_game.setup.traits.len();
    ui.horizontal(|ui| {
        ui.add(
            egui::Label::new(
                RichText::new(format!(
                    "{profession} · {traits} traits · {} points left",
                    menus.new_game.points_left()
                ))
                .size(theme::FONT_HELP * scale)
                .color(theme::TEXT_MUTED),
            )
            .wrap_mode(TextWrapMode::Extend),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let size = vec2(180.0 * scale, theme::BTN_HEIGHT * scale);
            if theme::menu_button(
                ui,
                "Start world",
                size,
                scale,
                ButtonTone::Safe,
                menus.new_game.can_start(),
            )
            .clicked()
            {
                start = true;
            }
            ui.add_space(8.0 * scale);
            if theme::menu_button(ui, "Back (Esc)", size, scale, ButtonTone::Default, true)
                .clicked()
            {
                menus.screen = Screen::Main;
            }
        });
    });
    start
}
