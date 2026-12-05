//! Radio Distress tab: the rescue calls the player can accept (at most `max_accepted`).

use engine::egui::{self, Color32, CornerRadius, Frame, Margin, RichText, ScrollArea, Stroke};

use super::super::action::CampAction;
use super::super::state::CampUiState;
use super::tabs::DistressTabInfo;

/// Header line: "Accepted N of M".
pub fn accepted_header(info: &DistressTabInfo) -> String {
    format!("Accepted {} of {}", info.accepted, info.max_accepted)
}

/// Text on the disabled Accept button when the board is full: "Full: N of M".
pub fn full_text(info: &DistressTabInfo) -> String {
    format!("Full: {} of {}", info.accepted, info.max_accepted)
}

/// True when another call can still be accepted.
pub fn can_accept(info: &DistressTabInfo) -> bool {
    info.accepted < info.max_accepted
}

/// Draws the Radio Distress list. Returns Accept / Abandon actions.
pub fn draw_radio(ui: &mut egui::Ui, _state: &mut CampUiState, info: &DistressTabInfo) -> Option<CampAction> {
    let mut action = None;

    ui.label(
        RichText::new(accepted_header(info))
            .size(16.0)
            .color(Color32::from_rgb(204, 217, 230))
            .strong(),
    );
    ui.add_space(6.0);

    if info.rows.is_empty() {
        ui.label(RichText::new("No radio calls right now. New calls come at dawn.").color(Color32::GRAY));
        return None;
    }

    let full = !can_accept(info);
    // egui list height: same as the bounty lists on the Quick tab.
    const LIST_HEIGHT: f32 = 380.0; // new: DECISIONS 2026-12-05 (same list height as the bounty lists)
    ScrollArea::vertical()
        .id_salt("radio_calls_scroll")
        .max_height(LIST_HEIGHT)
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
                                    if ui.button("Abandon").clicked() {
                                        action = Some(CampAction::AbandonDistress { id: row.id.clone() });
                                    }
                                } else if full {
                                    ui.add_enabled(false, egui::Button::new(full_text(info)));
                                } else if ui.button("Accept").clicked() {
                                    action = Some(CampAction::AcceptDistress { id: row.id.clone() });
                                }
                            });
                        });
                    });
                ui.add_space(4.0);
            }
        });

    action
}
