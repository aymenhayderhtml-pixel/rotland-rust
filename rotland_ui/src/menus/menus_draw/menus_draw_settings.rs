//! egui 0.37 tabbed Settings menu (Video, Audio, Controls, Gameplay).

use engine::egui::{
    self, Align, Id, Layout, RichText, ScrollArea, TextWrapMode, vec2,
};

use crate::menus::theme::{self, ButtonTone};
use crate::menus::{MenuAction, Menus};

mod audio;
mod controls;
mod gameplay;
mod row;
mod video;

use audio::draw_audio_tab;
use controls::draw_controls_tab;
use gameplay::draw_gameplay_tab;
use video::draw_video_tab;

const SAVED_FLASH_SECS: f64 = 2.0; // new: DECISIONS 2026-11-21

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Hash)]
enum SettingsTab {
    #[default]
    Video,
    Audio,
    Controls,
    Gameplay,
}

impl SettingsTab {
    const ALL: [Self; 4] = [Self::Video, Self::Audio, Self::Controls, Self::Gameplay];

    fn label(self) -> &'static str {
        match self {
            Self::Video => "Video",
            Self::Audio => "Audio",
            Self::Controls => "Controls",
            Self::Gameplay => "Gameplay",
        }
    }
}

pub fn draw_settings(
    menus: &mut Menus,
    ui: &mut egui::Ui,
    screen_height: f32,
    scale: f32,
) -> Option<MenuAction> {
    let mut changed = false;

    let tab_id = Id::unique("rotland_settings_tab");
    let saved_id = Id::unique("rotland_settings_saved_at");
    let prev_tab = ui
        .ctx()
        .data_mut(|d| *d.get_temp_mut_or_default::<SettingsTab>(tab_id));
    let mut tab = prev_tab;
    let now = ui.ctx().input(|i| i.time);
    let saved_at = ui.ctx().data(|d| d.get_temp::<f64>(saved_id));
    let show_saved = saved_at.is_some_and(|t| now >= t && (now - t) < SAVED_FLASH_SECS);

    // Wide enough to comfortably contain keys_ui's 540px inner frame plus scrollbars at all scales.
    let inner_w = (640.0 * scale).max(600.0); // new: DECISIONS 2026-11-21
    let content_h = (screen_height * 0.54).clamp(340.0 * scale, 540.0 * scale); // new: DECISIONS 2026-11-21
    let row_w = inner_w - 18.0 * scale; // new: DECISIONS 2026-11-21

    let frame_resp = theme::panel_frame(scale, theme::BORDER).show(ui, |ui| {
        ui.set_width(inner_w);
        ui.vertical(|ui| {
            draw_settings_header(ui, inner_w, scale, show_saved);

            ui.add_space(12.0 * scale);

            draw_settings_tab_bar(ui, inner_w, scale, &mut tab);

            if tab != prev_tab {
                menus.keys_ui.cancel();
                ui.ctx().data_mut(|d| d.insert_temp(tab_id, tab));
            }

            theme::paint_divider(ui, inner_w, scale);
            ui.add_space(12.0 * scale);

            changed |= draw_settings_tab_body(menus, ui, tab, row_w, content_h, scale);

            ui.add_space(12.0 * scale);
            theme::paint_divider(ui, inner_w, scale);
            ui.add_space(14.0 * scale);

            draw_settings_action_bar(menus, ui, inner_w, scale, saved_id, now, &mut changed);
        });
    });

    theme::paint_top_accent(ui, frame_resp.response.rect, theme::ACCENT, scale);

    if changed {
        menus.settings.clamp();
        Some(MenuAction::SettingsChanged(menus.settings.clone()))
    } else {
        None
    }
}

fn draw_settings_header(ui: &mut egui::Ui, inner_w: f32, scale: f32, show_saved: bool) {
    // Header row
    ui.horizontal(|ui| {
        ui.set_width(inner_w);
        ui.add(
            egui::Label::new(
                RichText::new("SETTINGS")
                    .size(theme::FONT_HEADING * scale)
                    .color(theme::TEXT_PRIMARY)
                    .strong(),
            )
            .wrap_mode(TextWrapMode::Extend),
        );
        if show_saved {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(
                    egui::Label::new(
                        RichText::new("Settings saved")
                            .size(theme::FONT_HELP * scale)
                            .color(theme::SAFE)
                            .strong(),
                    )
                    .wrap_mode(TextWrapMode::Extend),
                );
            });
        }
    });
}

fn draw_settings_tab_bar(ui: &mut egui::Ui, inner_w: f32, scale: f32, tab: &mut SettingsTab) {
    // Top tab bar: Video | Audio | Controls | Gameplay
    let tab_gap = 6.0 * scale; // new: DECISIONS 2026-11-21
    let tab_w = (inner_w - tab_gap * (SettingsTab::ALL.len() as f32 - 1.0))
        / SettingsTab::ALL.len() as f32;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = tab_gap;
        for candidate in SettingsTab::ALL {
            if theme::tab_button(ui, candidate.label(), tab_w, scale, *tab == candidate).clicked() {
                *tab = candidate;
            }
        }
    });
}

fn draw_settings_tab_body(
    menus: &mut Menus,
    ui: &mut egui::Ui,
    tab: SettingsTab,
    row_w: f32,
    content_h: f32,
    scale: f32,
) -> bool {
    let mut changed = false;
    // Fixed-height scrollable tab body prevents panel jumps between tabs
    ScrollArea::vertical()
        .id_salt(("settings_tab_scroll", tab))
        .max_height(content_h)
        .show(ui, |ui| {
            ui.set_width(row_w);
            ui.set_min_height(content_h);
            match tab {
                SettingsTab::Video => changed |= draw_video_tab(menus, ui, row_w, scale),
                SettingsTab::Audio => changed |= draw_audio_tab(menus, ui, row_w, scale),
                SettingsTab::Controls => {
                    changed |= draw_controls_tab(menus, ui, row_w, scale);
                }
                SettingsTab::Gameplay => {
                    changed |= draw_gameplay_tab(menus, ui, row_w, scale);
                }
            }
        });
    changed
}

fn draw_settings_action_bar(
    menus: &mut Menus,
    ui: &mut egui::Ui,
    inner_w: f32,
    scale: f32,
    saved_id: Id,
    now: f64,
    changed: &mut bool,
) {
    // Bottom action bar: Back (left) and Apply (right)
    let btn_size = vec2(180.0 * scale, theme::BTN_HEIGHT * scale); // new: DECISIONS 2026-11-21
    ui.horizontal(|ui| {
        ui.set_width(inner_w);
        if theme::menu_button(ui, "Back (Esc)", btn_size, scale, ButtonTone::Default, true).clicked() {
            menus.press_back();
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::menu_button(ui, "Apply", btn_size, scale, ButtonTone::Safe, true).clicked() {
                menus.settings.clamp();
                menus.save_settings();
                ui.ctx().data_mut(|d| d.insert_temp(saved_id, now));
                *changed = true;
            }
        });
    });
}
