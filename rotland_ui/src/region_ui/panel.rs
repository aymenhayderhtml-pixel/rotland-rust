//! Right-hand detail & leader-orders panel for the selected territory.

use engine::egui::{
    self, vec2, Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke,
};
use game::region::{RegionConfig, RegionOrder, RegionState, Territory, TerritoryDef};

use super::state::{
    owner_color, owner_label, FactionColor, LeaderOption, RegionUiState, BG_PANEL, BORDER_BRASS,
    TEXT_CREAM, TEXT_MUTED,
};

const FOCUS_OPTIONS: [(&str, &str); 4] = [
    ("balanced", "Balanced"),
    ("food", "Food"),
    ("defence", "Defence"),
    ("scavenge", "Scavenge"),
];

const CARAVAN_AMOUNTS: [f32; 3] = [10.0, 25.0, 50.0];

/// Draws the territory inspection panel and player-holding order buttons.
pub(super) fn draw_side_panel(
    ui: &mut egui::Ui,
    cfg: &RegionConfig,
    state: &RegionState,
    ui_state: &mut RegionUiState,
    survivors: &[LeaderOption],
    factions: &[FactionColor],
) -> Option<RegionOrder> {
    let mut order = None;
    Frame::NONE
        .fill(BG_PANEL)
        .inner_margin(Margin::same(12))
        .corner_radius(CornerRadius::same(4))
        .stroke(Stroke::new(1.5, BORDER_BRASS))
        .show(ui, |ui| {
            ui.set_min_height(ui.available_height());
            ScrollArea::vertical().show(ui, |ui| {
                let Some(sel_id) = ui_state.selected.as_deref() else {
                    ui.label(
                        RichText::new("Click a territory on the map to view its details.")
                            .size(14.0)
                            .color(TEXT_MUTED),
                    );
                    return;
                };
                let (Some(def), Some(t)) = (cfg.territory(sel_id), state.get(sel_id)) else {
                    ui.label(RichText::new("Territory not found.").color(TEXT_MUTED));
                    return;
                };
                draw_details(ui, def, t, survivors, factions);
                if t.owner == "player" {
                    ui.add_space(10.0);
                    ui.separator();
                    ui.add_space(6.0);
                    order = draw_player_orders(ui, cfg, state, t, ui_state, survivors);
                }
            });
        });
    order
}

fn draw_details(
    ui: &mut egui::Ui,
    def: &TerritoryDef,
    t: &Territory,
    survivors: &[LeaderOption],
    factions: &[FactionColor],
) {
    ui.label(RichText::new(&def.name).size(19.0).strong().color(TEXT_CREAM));
    ui.add_space(6.0);

    let owner_col = owner_color(&t.owner, factions);
    let owner_name = owner_label(&t.owner, factions);
    let threat_pct = (t.threat.clamp(0.0, 1.0) * 100.0).round() as i32;
    let leader_text = match t.leader.as_deref() {
        Some(id) => survivors
            .iter()
            .find(|s| s.id == id)
            .map_or_else(|| id.to_string(), |s| s.label.clone()),
        None => "None".to_string(),
    };

    stat_row(ui, "Kind", &def.kind, TEXT_CREAM);
    stat_row(ui, "Owner", &owner_name, owner_col);
    stat_row(ui, "Population", &t.population.to_string(), TEXT_CREAM);
    stat_row(ui, "Food", &format!("{:.1}", t.food), TEXT_CREAM);
    stat_row(ui, "Defence", &format!("{:.1}", t.defence), TEXT_CREAM);
    stat_row(ui, "Horde", &format!("{:.1}", t.horde), TEXT_CREAM);
    stat_row(
        ui,
        "Threat",
        &format!("{threat_pct}%"),
        if threat_pct >= 50 { Color32::from_rgb(235, 95, 85) } else { TEXT_CREAM },
    );
    stat_row(ui, "Morale", &format!("{:.0}%", t.morale.clamp(0.0, 100.0)), TEXT_CREAM);
    stat_row(ui, "Leader", &leader_text, TEXT_CREAM);
}

fn stat_row(ui: &mut egui::Ui, label: &str, value: &str, value_col: Color32) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).size(13.5).color(TEXT_MUTED));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(RichText::new(value).size(13.5).strong().color(value_col));
        });
    });
}

fn draw_player_orders(
    ui: &mut egui::Ui,
    cfg: &RegionConfig,
    state: &RegionState,
    t: &Territory,
    ui_state: &mut RegionUiState,
    survivors: &[LeaderOption],
) -> Option<RegionOrder> {
    let mut order = None;
    ui.label(RichText::new("Holding Orders").size(15.0).strong().color(TEXT_CREAM));
    ui.add_space(6.0);

    // Focus buttons
    ui.label(RichText::new("Work focus").size(13.0).color(TEXT_MUTED));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for (key, label) in FOCUS_OPTIONS {
            let active = t.focus == key;
            if ui.add(choice_button(label, active)).clicked() {
                order = Some(RegionOrder::SetFocus {
                    territory: t.id.clone(),
                    focus: key.to_string(),
                });
            }
        }
    });

    ui.add_space(10.0);

    // Send food caravan row
    ui.label(RichText::new("Send food").size(13.0).color(TEXT_MUTED));
    let targets: Vec<(&str, &str)> = state
        .territories
        .iter()
        .filter(|other| other.owner == "player" && other.id != t.id)
        .map(|other| {
            let name = cfg.territory(&other.id).map_or(other.id.as_str(), |d| d.name.as_str());
            (other.id.as_str(), name)
        })
        .collect();

    if targets.is_empty() {
        ui.label(
            RichText::new("Hold another territory to send a food caravan.")
                .size(12.5)
                .color(TEXT_MUTED),
        );
    } else {
        if ui_state
            .caravan_target
            .as_deref()
            .is_none_or(|cur| !targets.iter().any(|(id, _)| *id == cur))
        {
            ui_state.caravan_target = Some(targets[0].0.to_string());
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            for (id, name) in &targets {
                let active = ui_state.caravan_target.as_deref() == Some(*id);
                if ui.add(choice_button(name, active)).clicked() {
                    ui_state.caravan_target = Some((*id).to_string());
                }
            }
        });
        if let Some(target_id) = ui_state.caravan_target.clone() {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
                ui.label(RichText::new("Amount:").size(12.5).color(TEXT_MUTED));
                for amount in CARAVAN_AMOUNTS {
                    if ui.add(choice_button(&format!("{amount:.0}"), false)).clicked() {
                        order = Some(RegionOrder::SendCaravan {
                            from: t.id.clone(),
                            to: target_id.clone(),
                            food: amount,
                        });
                    }
                }
            });
        }
    }

    ui.add_space(10.0);

    // Leader picker
    ui.label(RichText::new("Leader").size(13.0).color(TEXT_MUTED));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        if ui.add(choice_button("None", t.leader.is_none())).clicked() {
            order = Some(RegionOrder::SetLeader {
                territory: t.id.clone(),
                survivor: None,
            });
        }
        for s in survivors {
            let active = t.leader.as_deref() == Some(s.id.as_str());
            if ui.add(choice_button(&s.label, active)).clicked() {
                order = Some(RegionOrder::SetLeader {
                    territory: t.id.clone(),
                    survivor: Some(s.id.clone()),
                });
            }
        }
    });
    if survivors.is_empty() {
        ui.label(RichText::new("No camp survivors available.").size(12.0).color(TEXT_MUTED));
    }

    // Order error text in red under the buttons
    if let Some((err_tid, msg)) = &ui_state.order_error
        && err_tid == &t.id
    {
        ui.add_space(8.0);
        ui.label(RichText::new(msg).size(13.0).color(Color32::from_rgb(232, 82, 76)));
    }

    order
}

fn choice_button(label: &str, active: bool) -> egui::Button<'static> {
    let (fill, text_col, stroke) = if active {
        (
            Color32::from_rgb(66, 98, 68),
            Color32::from_rgb(245, 240, 224),
            Stroke::new(1.5, Color32::from_rgb(148, 198, 134)),
        )
    } else {
        (
            Color32::from_rgb(46, 42, 35),
            TEXT_CREAM,
            Stroke::new(1.0, BORDER_BRASS),
        )
    };
    egui::Button::new(RichText::new(label).size(12.5).color(text_col))
        .fill(fill)
        .stroke(stroke)
}
