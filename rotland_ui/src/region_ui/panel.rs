//! Right-hand detail & leader-orders panel for the selected territory.

use engine::egui::{
    self, vec2, Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke,
};
use game::adapt::Variant;
use game::region::lords::HordeLord;
use game::region::{RegionConfig, RegionOrder, RegionState, Territory, TerritoryDef};

use super::state::{
    owner_color, owner_label, FactionColor, LeaderOption, RegionTab, RegionUiState, WarLogEntry,
    BG_PANEL, BORDER_BRASS, TEXT_CREAM, TEXT_MUTED,
};

const FOCUS_OPTIONS: [(&str, &str); 4] = [
    ("balanced", "Balanced"),
    ("food", "Food"),
    ("defence", "Defence"),
    ("scavenge", "Scavenge"),
];

const CARAVAN_AMOUNTS: [f32; 3] = [10.0, 25.0, 50.0];

const SQUAD_MISSIONS: [(&str, &str); 3] = [
    ("attack", "Attack"),
    ("defend", "Defend"),
    ("scout", "Scout"),
];

/// Draws the territory inspection panel (or Factions / War log tab) and player-holding order buttons.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_side_panel(
    ui: &mut egui::Ui,
    cfg: &RegionConfig,
    state: &RegionState,
    ui_state: &mut RegionUiState,
    survivors: &[LeaderOption],
    factions: &[FactionColor],
    adapt_weights: Option<&[(Variant, f32)]>,
    war_log: &[WarLogEntry],
    burning: &[&str],
) -> Option<RegionOrder> {
    let mut order = None;
    Frame::NONE
        .fill(BG_PANEL)
        .inner_margin(Margin::same(12))
        .corner_radius(CornerRadius::same(4))
        .stroke(Stroke::new(1.5, BORDER_BRASS))
        .show(ui, |ui| {
            ui.set_min_height(ui.available_height());
            draw_panel_tabs(ui, state, ui_state);
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            ScrollArea::vertical().show(ui, |ui| {
                match ui_state.tab {
                    RegionTab::Factions => {
                        order = super::factions::draw_factions_panel(ui, state, ui_state, factions);
                        return;
                    }
                    RegionTab::WarLog => {
                        super::war_log::draw_war_log_panel(ui, war_log);
                        return;
                    }
                    RegionTab::Territory => {}
                }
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
                let lord = state.lords.iter().find(|l| l.territory == t.id);
                let is_burning = burning.contains(&t.id.as_str());
                draw_details(ui, def, t, lord, is_burning, survivors, factions, adapt_weights);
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

fn draw_panel_tabs(ui: &mut egui::Ui, state: &RegionState, ui_state: &mut RegionUiState) {
    let demands = state.tribute_demands.values().filter(|&&v| v > 0.0).count();
    let factions_label = if demands > 0 {
        format!("Factions ({demands})")
    } else {
        "Factions".to_string()
    };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
        for (tab, label) in [
            (RegionTab::Territory, "Territory"),
            (RegionTab::Factions, factions_label.as_str()),
            (RegionTab::WarLog, "War log"),
        ] {
            if ui.add(choice_button(label, ui_state.tab == tab)).clicked() && ui_state.tab != tab {
                ui_state.tab = tab;
                ui_state.clear_error();
            }
        }
    });
}

#[allow(clippy::too_many_arguments)]
fn draw_details(
    ui: &mut egui::Ui,
    def: &TerritoryDef,
    t: &Territory,
    lord: Option<&HordeLord>,
    is_burning: bool,
    survivors: &[LeaderOption],
    factions: &[FactionColor],
    adapt_weights: Option<&[(Variant, f32)]>,
) {
    ui.label(RichText::new(&def.name).size(19.0).strong().color(TEXT_CREAM));
    if let Some(lord) = lord {
        ui.label(
            RichText::new(format!("Led by {}", lord.name))
                .size(13.5)
                .strong()
                .color(Color32::from_rgb(245, 200, 72)),
        );
    }
    if is_burning {
        ui.label(
            RichText::new("Burning (recently raided or overrun)")
                .size(12.5)
                .strong()
                .color(Color32::from_rgb(245, 118, 56)),
        );
    }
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
    if let Some(summary) = adapt_weights.and_then(format_adapt_summary) {
        ui.add_space(4.0);
        ui.label(
            RichText::new(format!("The dead here: {summary}"))
                .size(13.0)
                .color(Color32::from_rgb(222, 186, 132)),
        );
    }
}

fn format_adapt_summary(weights: &[(Variant, f32)]) -> Option<String> {
    let mut total = 0.0_f32;
    let mut charred = 0.0_f32;
    let mut armoured = 0.0_f32;
    let mut keen = 0.0_f32;
    for &(variant, weight) in weights {
        if !weight.is_finite() || weight <= 0.0 {
            continue;
        }
        total += weight;
        match variant {
            Variant::Normal => {}
            Variant::Charred => charred += weight,
            Variant::Armoured => armoured += weight,
            Variant::Keen => keen += weight,
        }
    }
    if total <= 0.0 {
        return None;
    }
    let mut entries = [
        ("resist fire", charred),
        ("armoured", armoured),
        ("keen", keen),
    ];
    entries.sort_by(|a, b| b.1.total_cmp(&a.1));
    let parts: Vec<String> = entries
        .into_iter()
        .filter_map(|(label, w)| {
            let pct = ((w / total) * 100.0).round() as i32;
            (pct > 0).then(|| format!("{label} {pct}%"))
        })
        .collect();
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(", "))
    }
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

    // Send squad row
    if let Some(sq) = draw_send_squad(ui, cfg, t, ui_state) {
        order = Some(sq);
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

pub(super) fn choice_button(label: &str, active: bool) -> egui::Button<'static> {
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

fn draw_send_squad(
    ui: &mut egui::Ui,
    cfg: &RegionConfig,
    t: &Territory,
    ui_state: &mut RegionUiState,
) -> Option<RegionOrder> {
    let mut order = None;
    ui.label(RichText::new("Send squad").size(13.0).color(TEXT_MUTED));

    let targets = neighbour_targets(cfg, &t.id);
    if targets.is_empty() {
        ui.label(
            RichText::new("No neighbouring territories.")
                .size(12.5)
                .color(TEXT_MUTED),
        );
        return None;
    }

    let sizes = squad_size_options(t.population);
    if sizes.is_empty() {
        ui.label(
            RichText::new("Not enough population to send a squad.")
                .size(12.5)
                .color(TEXT_MUTED),
        );
        return None;
    }

    if ui_state
        .squad_target
        .as_deref()
        .is_none_or(|cur| !targets.iter().any(|(id, _)| *id == cur))
    {
        ui_state.squad_target = Some(targets[0].0.to_string());
    }
    if ui_state.squad_size.is_none_or(|cur| !sizes.contains(&cur)) {
        ui_state.squad_size = Some(sizes[0]);
    }

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
        for (id, name) in &targets {
            let active = ui_state.squad_target.as_deref() == Some(*id);
            if ui.add(choice_button(name, active)).clicked() {
                ui_state.squad_target = Some((*id).to_string());
            }
        }
    });

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
        ui.label(RichText::new("Size:").size(12.5).color(TEXT_MUTED));
        for size in &sizes {
            let active = ui_state.squad_size == Some(*size);
            if ui.add(choice_button(&size.to_string(), active)).clicked() {
                ui_state.squad_size = Some(*size);
            }
        }
    });

    if let (Some(target_id), Some(size)) = (ui_state.squad_target.clone(), ui_state.squad_size) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);
            ui.label(RichText::new("Mission:").size(12.5).color(TEXT_MUTED));
            for (mission, label) in SQUAD_MISSIONS {
                if ui.add(choice_button(label, false)).clicked() {
                    order = Some(RegionOrder::SendSquad {
                        from: t.id.clone(),
                        to: target_id.clone(),
                        size,
                        mission: mission.to_string(),
                    });
                }
            }
        });
    }

    order
}

fn neighbour_targets<'a>(cfg: &'a RegionConfig, id: &str) -> Vec<(&'a str, &'a str)> {
    let mut out = Vec::new();
    for pair in &cfg.neighbours {
        let other = if pair[0] == id {
            pair[1].as_str()
        } else if pair[1] == id {
            pair[0].as_str()
        } else {
            continue;
        };
        if let Some(def) = cfg.territory(other)
            && !out.iter().any(|(seen, _)| *seen == def.id.as_str())
        {
            out.push((def.id.as_str(), def.name.as_str()));
        }
    }
    out
}

fn squad_size_options(population: u32) -> Vec<u32> {
    if population == 0 {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(3);
    for base in [5, 10, 20] {
        let capped = base.min(population);
        if out.last().copied() != Some(capped) {
            out.push(capped);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squad_size_options_caps_and_dedups_by_population() {
        assert_eq!(squad_size_options(0), Vec::<u32>::new());
        assert_eq!(squad_size_options(3), vec![3]);
        assert_eq!(squad_size_options(5), vec![5]);
        assert_eq!(squad_size_options(10), vec![5, 10]);
        assert_eq!(squad_size_options(12), vec![5, 10, 12]);
        assert_eq!(squad_size_options(30), vec![5, 10, 20]);
    }

    #[test]
    fn neighbour_targets_lists_unique_connected_places() {
        let cfg = RegionConfig::from_json(
            r#"{
                "territories":[
                    {"id":"camp","name":"Camp","center":[0,0],"radius":100,"kind":"camp","startOwner":"player","population":20},
                    {"id":"mill","name":"Mill Farm","center":[200,0],"radius":100,"kind":"farm","startOwner":"none","population":10},
                    {"id":"town","name":"Halden","center":[0,200],"radius":100,"kind":"town","startOwner":"zombies","population":0}
                ],
                "neighbours":[["camp","mill"],["town","camp"],["mill","camp"]]
            }"#,
        )
        .unwrap();
        assert_eq!(
            neighbour_targets(&cfg, "camp"),
            vec![("mill", "Mill Farm"), ("town", "Halden")]
        );
    }

    #[test]
    fn adapt_summary_formats_shares_and_skips_plain() {
        assert_eq!(format_adapt_summary(&[]), None);
        assert_eq!(format_adapt_summary(&[(Variant::Normal, 1.0)]), None);
        assert_eq!(
            format_adapt_summary(&[
                (Variant::Normal, 0.6),
                (Variant::Charred, 0.3),
                (Variant::Armoured, 0.1),
            ]),
            Some("resist fire 30%, armoured 10%".to_string())
        );
        assert_eq!(
            format_adapt_summary(&[
                (Variant::Normal, 5.0),
                (Variant::Keen, 2.0),
                (Variant::Charred, 3.0),
                (Variant::Armoured, f32::NAN),
            ]),
            Some("resist fire 30%, keen 20%".to_string())
        );
    }
}
