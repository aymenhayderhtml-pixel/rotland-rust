//! Upgrade tab for the Gunsmith screen: pick a weapon, manage 5 attachment slots, and preview stat bars.

use engine::egui::{self, vec2};

use crate::hud::IconCache;
use crate::shop_ui;

use super::action::GunsmithAction;
use super::screen::{GunsmithLayout, GunsmithUiState};
use super::{GunsmithView, GunsmithWeaponStats};

mod cards;
mod footer;
mod layout;

use cards::draw_slots_panel;
use footer::draw_stat_comparison;
use layout::draw_weapon_picker;

/// Draws the Upgrade tab: weapon list on the left, 5 slots + before/after stat bars on the right.
pub fn draw_upgrade(
    ui: &mut egui::Ui,
    state: &mut GunsmithUiState,
    view: &GunsmithView,
    layout: &GunsmithLayout,
    mut icons: Option<&mut IconCache>,
) -> Option<GunsmithAction> {
    if view.upgrade_weapons.is_empty() {
        shop_ui::draw_empty_state(ui, 40.0, "No upgradable weapons in your bag.");
        return None;
    }

    if !state
        .selected_upgrade_slot
        .is_some_and(|s| view.upgrade_weapons.iter().any(|w| w.slot == s))
    {
        state.selected_upgrade_slot = Some(view.upgrade_weapons[0].slot);
    }

    let mut action = None;
    let selected_slot = state.selected_upgrade_slot.unwrap_or(view.upgrade_weapons[0].slot);
    let selected_weapon = view
        .upgrade_weapons
        .iter()
        .find(|w| w.slot == selected_slot)
        .unwrap_or(&view.upgrade_weapons[0]);

    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = layout.upgrade_gap;
        draw_weapon_picker(ui, state, view, selected_weapon.slot, layout, icons.as_deref_mut());

        ui.allocate_ui_with_layout(
            vec2(layout.upgrade_right_width, layout.body_height),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(layout.upgrade_right_width);
                ui.set_max_width(layout.upgrade_right_width);
                let mut preview_stats: Option<GunsmithWeaponStats> = None;

                ui.allocate_ui_with_layout(
                    vec2(layout.upgrade_right_width, layout.upgrade_slots_height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_max_width(layout.upgrade_right_width);
                        ui.set_min_height(layout.upgrade_slots_height);
                        ui.set_max_height(layout.upgrade_slots_height);
                        let (act, preview) = draw_slots_panel(
                            ui,
                            state,
                            selected_weapon,
                            view.scrap_count,
                            layout,
                            icons,
                        );
                        action = act;
                        preview_stats = preview;
                    },
                );

                ui.add_space(6.0);
                ui.allocate_ui_with_layout(
                    vec2(layout.upgrade_right_width, layout.upgrade_stats_height),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| {
                        ui.set_max_width(layout.upgrade_right_width);
                        draw_stat_comparison(
                            ui,
                            &selected_weapon.base_stats,
                            preview_stats.as_ref().unwrap_or(&selected_weapon.base_stats),
                            layout.upgrade_right_width,
                        );
                    },
                );
            },
        );
    });

    action
}
