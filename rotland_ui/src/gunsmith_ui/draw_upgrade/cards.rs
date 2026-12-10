//! Attachment slot buttons, fitted-mod card and mod option rows for the Upgrade tab.

use engine::egui::{self, Color32, RichText, ScrollArea, Sense, vec2};

use crate::hud::IconCache;
use crate::menus::theme;
use crate::shop_ui;

use super::super::action::{GunsmithAction, GunsmithSlot};
use super::super::screen::{GunsmithLayout, GunsmithUiState};
use super::super::{
    GunsmithFittedMod, GunsmithModOption, GunsmithSlotState, GunsmithUpgradeWeapon,
    GunsmithWeaponStats, draw_item_icon, draw_scrap_badge,
};

pub(super) fn draw_slots_panel(
    ui: &mut egui::Ui,
    state: &mut GunsmithUiState,
    weapon: &GunsmithUpgradeWeapon,
    player_scrap: u32,
    layout: &GunsmithLayout,
    mut icons: Option<&mut IconCache>,
) -> (Option<GunsmithAction>, Option<GunsmithWeaponStats>) {
    let mut action = None;
    let mut preview_stats = None;

    draw_slot_buttons(ui, state, weapon, layout);

    ui.add_space(4.0);
    let scroll_h = (layout.upgrade_slots_height - 64.0).max(76.0);
    let active_slot = state.selected_attach_slot;

    ScrollArea::vertical()
        .id_salt("gunsmith_slot_options")
        .max_height(scroll_h)
        .show(ui, |ui| {
            let slot_scroll_w = (layout.upgrade_right_width - 14.0).max(200.0);
            ui.set_width(slot_scroll_w);
            ui.set_max_width(slot_scroll_w);
            let Some(slot_info) = find_slot(weapon, active_slot) else {
                ui.label("Slot unavailable.");
                return;
            };
            if !slot_info.supported {
                ui.label(
                    RichText::new(format!(
                        "{} does not accept {} attachments.",
                        weapon.name,
                        active_slot.label()
                    ))
                    .size(13.5)
                    .color(theme::TEXT_MUTED),
                );
                return;
            }

            let row_w = (slot_scroll_w - 16.0).max(160.0);
            if let Some(fitted) = &slot_info.fitted_mod {
                if let Some(act) =
                    draw_fitted_mod_card(ui, weapon, fitted, icons.as_deref_mut(), row_w)
                {
                    action = Some(act);
                }
                ui.add_space(4.0);
            }

            let (opt_action, opt_preview) = draw_mod_options(
                ui,
                state,
                slot_info,
                weapon.slot,
                player_scrap,
                row_w,
                icons,
            );
            if opt_action.is_some() {
                action = opt_action;
            }
            if opt_preview.is_some() {
                preview_stats = opt_preview;
            }
        });

    (action, preview_stats)
}

/// The attachment slot buttons along the top.
fn draw_slot_buttons(
    ui: &mut egui::Ui,
    state: &mut GunsmithUiState,
    weapon: &GunsmithUpgradeWeapon,
    layout: &GunsmithLayout,
) {
    let slot_btn_w =
        ((layout.upgrade_right_width - 32.0) / GunsmithSlot::ALL.len() as f32).max(60.0);

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for kind in GunsmithSlot::ALL {
            let slot_state = find_slot(weapon, kind);
            let is_sel = state.selected_attach_slot == kind;
            let label = match slot_state {
                Some(s) if !s.supported => "N/A",
                Some(s) => s.fitted_mod.as_ref().map_or("Empty", |m| m.name.as_str()),
                None => "Empty",
            };
            let fill = if is_sel { theme::ACCENT_SUBTLE } else { theme::CARD_BG };
            let border = if is_sel { theme::ACCENT } else { theme::BORDER };
            let resp = shop_ui::gunsmith_card_frame(fill, border, 6, 5).show(ui, |ui| {
                ui.set_width((slot_btn_w - 12.0).max(48.0));
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let title_color = if is_sel { theme::ACCENT_HOVER } else { theme::TEXT_MUTED };
                    ui.label(RichText::new(kind.label()).size(12.0).color(title_color).strong());
                    ui.add(
                        egui::Label::new(
                            RichText::new(label).size(11.5).color(theme::TEXT_PRIMARY),
                        )
                        .truncate(),
                    );
                });
            });
            if resp.response.interact(Sense::click()).clicked() {
                state.select_attach_slot(kind);
            }
        }
    });
}

/// The card for the attachment currently fitted in the selected slot.
fn draw_fitted_mod_card(
    ui: &mut egui::Ui,
    weapon: &GunsmithUpgradeWeapon,
    fitted: &GunsmithFittedMod,
    icons: Option<&mut IconCache>,
    row_w: f32,
) -> Option<GunsmithAction> {
    let mut action = None;
    shop_ui::gunsmith_card_frame(Color32::from_rgb(28, 38, 30), theme::SAFE, 7, 5)
        .show(ui, |ui| {
            ui.set_width(row_w);
            ui.set_max_width(row_w);
            ui.horizontal(|ui| {
                draw_item_icon(
                    ui,
                    icons,
                    &fitted.id,
                    &fitted.name,
                    "#68a357",
                    vec2(28.0, 28.0),
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(
                        RichText::new(format!("Fitted: {}", fitted.name))
                            .size(13.5)
                            .color(theme::SAFE_HOVER)
                            .strong(),
                    );
                    if !fitted.summary.is_empty() {
                        ui.label(
                            RichText::new(&fitted.summary)
                                .size(11.5)
                                .color(theme::TEXT_MUTED),
                        );
                    }
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Remove").clicked() {
                        action = Some(GunsmithAction::RemoveMod {
                            weapon_slot: weapon.slot,
                            attachment_id: fitted.id.clone(),
                        });
                    }
                });
            });
        });
    action
}

/// The list of fit-able attachment options for the selected slot.
fn draw_mod_options(
    ui: &mut egui::Ui,
    state: &mut GunsmithUiState,
    slot_info: &GunsmithSlotState,
    weapon_slot: usize,
    player_scrap: u32,
    row_w: f32,
    mut icons: Option<&mut IconCache>,
) -> (Option<GunsmithAction>, Option<GunsmithWeaponStats>) {
    let mut action = None;
    let mut preview_stats = None;

    if slot_info.options.is_empty() {
        ui.label(
            RichText::new("No attachment options available for this slot.")
                .size(13.0)
                .color(theme::TEXT_MUTED),
        );
    } else {
        let mut any_hovered = false;
        for opt in &slot_info.options {
            let is_fitted = slot_info.fitted_mod.as_ref().is_some_and(|m| m.id == opt.id);
            let (opt_act, hovered) = draw_mod_option_row(
                ui,
                weapon_slot,
                opt,
                is_fitted,
                player_scrap,
                row_w,
                icons.as_deref_mut(),
            );
            if hovered {
                any_hovered = true;
                state.hovered_mod = Some(opt.id.clone());
                preview_stats = Some(opt.after_stats);
            }
            if opt_act.is_some() {
                action = opt_act;
            }
            ui.add_space(4.0);
        }
        if !any_hovered {
            state.hovered_mod = None;
        }
    }

    (action, preview_stats)
}

fn draw_mod_option_row(
    ui: &mut egui::Ui,
    weapon_slot: usize,
    opt: &GunsmithModOption,
    is_fitted: bool,
    player_scrap: u32,
    row_w: f32,
    mut icons: Option<&mut IconCache>,
) -> (Option<GunsmithAction>, bool) {
    let mut action = None;
    // price_scrap is the real charge: labour only when owned, buy-and-fit otherwise.
    let cost = opt.price_scrap;
    let can_afford = player_scrap >= cost;
    let can_fit = !is_fitted && opt.locked_reason.is_none() && can_afford;

    let resp = shop_ui::gunsmith_card_frame(theme::CARD_BG, theme::BORDER, 6, 5).show(ui, |ui| {
        ui.set_width(row_w);
        ui.set_max_width(row_w);
        ui.horizontal(|ui| {
            draw_item_icon(ui, icons.as_deref_mut(), &opt.id, &opt.name, "#8b95a2", vec2(26.0, 26.0));
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                let color = if opt.locked_reason.is_some() {
                    theme::TEXT_DISABLED
                } else {
                    theme::TEXT_PRIMARY
                };
                ui.label(RichText::new(&opt.name).size(13.5).color(color).strong());
                if !opt.summary.is_empty() {
                    ui.label(RichText::new(&opt.summary).size(11.5).color(theme::TEXT_MUTED));
                }
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if is_fitted {
                    ui.add_enabled(false, egui::Button::new("Fitted"));
                } else if let Some(reason) = &opt.locked_reason {
                    ui.add_enabled(false, egui::Button::new(reason)).on_hover_text(reason);
                } else {
                    let mut btn = ui.add_enabled(can_fit, egui::Button::new("Fit"));
                    if !can_afford {
                        btn = btn.on_hover_text(format!("Need {cost} scrap metal"));
                    }
                    if btn.clicked() {
                        action = Some(GunsmithAction::FitMod {
                            weapon_slot,
                            attachment_id: opt.id.clone(),
                        });
                    }
                    if opt.owned_in_bag {
                        ui.label(
                            RichText::new("In bag")
                                .size(12.0)
                                .color(theme::SAFE_HOVER),
                        );
                    }
                    let c = if can_afford {
                        shop_ui::SCRAP_GOLD
                    } else {
                        theme::DANGER_HOVER
                    };
                    draw_scrap_badge(ui, icons, cost, 13.0, c);
                }
            });
        });
    });

    (action, resp.response.hovered())
}

fn find_slot(weapon: &GunsmithUpgradeWeapon, kind: GunsmithSlot) -> Option<&GunsmithSlotState> {
    weapon.slots.iter().find(|s| s.slot == kind)
}
