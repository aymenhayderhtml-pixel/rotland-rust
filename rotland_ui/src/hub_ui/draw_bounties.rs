//! egui 0.37 rendering for the Jobs tab in the player hub: one tab row with the same three
//! tabs as the camp Job Board (Quick Bounties, Field Contracts, Radio Distress).

use engine::egui::{self, Color32, CornerRadius, Frame, Margin, RichText, ScrollArea, Stroke};
use game::CLEAR_POI;

use super::action::HubAction;
use super::state::HubUiState;
use super::view::HubView;
use crate::camp_ui::JobTab;

/// The actions a Jobs tab row can offer. Only Radio Distress allows any of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HubJobAction {
    Accept,
    Abandon,
}

/// Rights on the hub Jobs tab: Radio Distress accept and abandon only; Quick and Field are read-only.
pub fn hub_tab_allows_action(tab: JobTab, action: HubJobAction) -> bool {
    match (tab, action) {
        (JobTab::Radio, HubJobAction::Accept | HubJobAction::Abandon) => true,
        (JobTab::Quick | JobTab::Field, _) => false,
    }
}

/// Egui memory id for the Jobs tab row (the hub keeps no state of its own for it).
fn tab_memory_id(ui: &egui::Ui) -> egui::Id {
    ui.make_persistent_id("hub_jobs_tab")
}

/// Draws the Jobs tab: a tab row, then the active tab. Returns an action only from Radio Distress.
pub fn draw_bounties(
    ui: &mut egui::Ui,
    _state: &mut HubUiState,
    view: &HubView,
) -> Option<HubAction> {
    let id = tab_memory_id(ui);
    let mut tab: JobTab = ui.data_mut(|d| d.get_temp(id)).unwrap_or_default();
    ui.horizontal(|ui| {
        for candidate in JobTab::ALL {
            let color = if candidate == tab {
                Color32::from_rgb(143, 194, 74)
            } else {
                Color32::from_rgb(180, 185, 190)
            };
            if ui.button(RichText::new(candidate.label()).size(14.0).color(color)).clicked() {
                tab = candidate;
                ui.data_mut(|d| d.insert_temp(id, candidate));
            }
        }
    });
    ui.add_space(8.0);

    match tab {
        JobTab::Quick => {
            draw_quick(ui, view);
            None
        }
        JobTab::Field => {
            draw_field(ui, view);
            None
        }
        JobTab::Radio => draw_radio(ui, view),
    }
}

/// Quick Bounties: read-only list of taken and offered bounties with progress.
fn draw_quick(ui: &mut egui::Ui, view: &HubView) {
    ui.label(RichText::new("Quick Bounties").size(20.0).strong().color(Color32::WHITE));
    ui.label(
        RichText::new("Take and claim bounties at the bounty board, here or at camp. Here you see your progress.")
            .size(13.0)
            .color(Color32::from_rgb(180, 185, 190)),
    );
    ui.add_space(8.0);

    ScrollArea::vertical()
        .id_salt("hub_bounties_scroll")
        .max_height(480.0)
        .show(ui, |ui| {
            if let Some(manager) = view.bounty_manager {
                let active = manager.active();
                let offered = manager.offered();
                let max_active = manager.max_active();

                // Section 1: Taken Bounties
                ui.label(
                    RichText::new(format!("Taken ({}/{max_active})", active.len()))
                        .size(16.0)
                        .strong()
                        .color(Color32::from_rgb(204, 217, 230)),
                );
                ui.add_space(4.0);

                Frame::NONE
                    .fill(Color32::from_rgb(26, 28, 32))
                    .inner_margin(Margin::same(10))
                    .corner_radius(CornerRadius::same(6))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(45, 48, 55)))
                    .show(ui, |ui| {
                        ui.set_width(700.0);
                        if active.is_empty() {
                            ui.label(
                                RichText::new("No bounties taken yet.")
                                    .size(13.0)
                                    .color(Color32::GRAY),
                            );
                        } else {
                            for bounty in active {
                                ui.label(
                                    RichText::new(format!("- {}", bounty.text))
                                        .size(14.0)
                                        .color(Color32::WHITE),
                                );
                                let progress_text = if bounty.is_done() {
                                    "Done. Claim it at the board.".to_string()
                                } else if bounty.bounty_type == CLEAR_POI {
                                    "Not cleared yet".to_string()
                                } else {
                                    format!("Progress {}/{}", bounty.progress, bounty.target)
                                };
                                ui.label(
                                    RichText::new(format!("    {progress_text}"))
                                        .size(13.0)
                                        .color(if bounty.is_done() {
                                            Color32::from_rgb(143, 194, 74)
                                        } else {
                                            Color32::from_rgb(180, 200, 220)
                                        }),
                                );
                                ui.add_space(4.0);
                            }
                        }
                    });

                ui.add_space(14.0);

                // Section 2: Offered Bounties
                ui.label(
                    RichText::new("Offered (today and this week)")
                        .size(16.0)
                        .strong()
                        .color(Color32::from_rgb(204, 217, 230)),
                );
                ui.add_space(4.0);

                Frame::NONE
                    .fill(Color32::from_rgb(26, 28, 32))
                    .inner_margin(Margin::same(10))
                    .corner_radius(CornerRadius::same(6))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(45, 48, 55)))
                    .show(ui, |ui| {
                        ui.set_width(700.0);
                        if offered.is_empty() {
                            ui.label(
                                RichText::new("Nothing on the board right now.")
                                    .size(13.0)
                                    .color(Color32::GRAY),
                            );
                        } else {
                            for bounty in offered {
                                let tag = if bounty.weekly { "Weekly" } else { "Today" };
                                ui.label(
                                    RichText::new(format!("- [{tag}] {}", bounty.text))
                                        .size(14.0)
                                        .color(Color32::WHITE),
                                );
                                ui.label(
                                    RichText::new(format!(
                                        "    ${} and {} XP",
                                        bounty.dollars, bounty.xp
                                    ))
                                    .size(13.0)
                                    .color(Color32::from_rgb(255, 230, 102)),
                                );
                                ui.add_space(4.0);
                            }
                        }
                    });
            } else {
                ui.label(RichText::new("Bounty board unavailable.").size(14.0).color(Color32::GRAY));
            }
        });
}

/// Field Contracts: read-only list of the taken guild tasks (accept them at the Guild, at camp).
fn draw_field(ui: &mut egui::Ui, view: &HubView) {
    ui.label(RichText::new("Field Contracts").size(20.0).strong().color(Color32::WHITE));
    ui.label(
        RichText::new("Take contracts at the Guild, at camp. Here you see your progress.")
            .size(13.0)
            .color(Color32::from_rgb(180, 185, 190)),
    );
    ui.add_space(8.0);

    let Some(guild) = view.guild else {
        ui.label(RichText::new("Guild records are not available.").size(14.0).color(Color32::GRAY));
        return;
    };
    let board = guild.board();
    ui.label(
        RichText::new(format!("Taken ({}/{})", board.active().len(), board.max_active))
            .size(16.0)
            .strong()
            .color(Color32::from_rgb(204, 217, 230)),
    );
    ui.add_space(4.0);
    Frame::NONE
        .fill(Color32::from_rgb(26, 28, 32))
        .inner_margin(Margin::same(10))
        .corner_radius(CornerRadius::same(6))
        .stroke(Stroke::new(1.0, Color32::from_rgb(45, 48, 55)))
        .show(ui, |ui| {
            ui.set_width(700.0);
            if board.active().is_empty() {
                ui.label(RichText::new("No field contracts taken yet.").size(13.0).color(Color32::GRAY));
            }
            for task in board.active() {
                ui.label(RichText::new(format!("- {}", task.title)).size(14.0).color(Color32::WHITE));
                let (text, color) = if task.is_done() {
                    ("Done. Claim it at the Guild.".to_string(), Color32::from_rgb(143, 194, 74))
                } else {
                    (format!("Progress {}/{}", task.progress, task.target), Color32::from_rgb(180, 200, 220))
                };
                ui.label(RichText::new(format!("    {text}")).size(13.0).color(color));
                ui.add_space(4.0);
            }
        });
}

/// Radio Distress: the offered and accepted rescue calls. Accept and Abandon return hub actions.
fn draw_radio(ui: &mut egui::Ui, view: &HubView) -> Option<HubAction> {
    let info = &view.distress;
    let mut action = None;
    ui.label(RichText::new("Radio Distress").size(20.0).strong().color(Color32::WHITE));
    ui.label(
        RichText::new(format!("Accepted {} of {}", info.accepted, info.max_accepted))
            .size(16.0)
            .strong()
            .color(Color32::from_rgb(204, 217, 230)),
    );
    ui.add_space(6.0);
    if info.rows.is_empty() {
        ui.label(RichText::new("No radio calls right now. New calls come at dawn.").color(Color32::GRAY));
        return None;
    }
    let full = info.accepted >= info.max_accepted;
    ScrollArea::vertical()
        .id_salt("hub_radio_calls_scroll")
        .max_height(480.0)
        .show(ui, |ui| {
            for row in &info.rows {
                Frame::NONE
                    .fill(Color32::from_rgb(28, 30, 34))
                    .inner_margin(Margin::same(10))
                    .corner_radius(CornerRadius::same(6))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(50, 54, 60)))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (status, color) = if row.accepted {
                                ("Accepted", Color32::from_rgb(143, 194, 74))
                            } else {
                                ("Offered", Color32::from_rgb(180, 185, 190))
                            };
                            ui.label(RichText::new(format!("{}\n{status}", row.name)).size(14.0).color(color));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                if row.accepted {
                                    if hub_tab_allows_action(JobTab::Radio, HubJobAction::Abandon)
                                        && ui.button("Abandon").clicked()
                                    {
                                        action = Some(HubAction::AbandonDistress { id: row.id.clone() });
                                    }
                                } else if full {
                                    ui.add_enabled(
                                        false,
                                        egui::Button::new(format!("Full: {} of {}", info.accepted, info.max_accepted)),
                                    );
                                } else if hub_tab_allows_action(JobTab::Radio, HubJobAction::Accept)
                                    && ui.button("Accept").clicked()
                                {
                                    action = Some(HubAction::AcceptDistress { id: row.id.clone() });
                                }
                            });
                        });
                    });
                ui.add_space(4.0);
            }
        });
    action
}
