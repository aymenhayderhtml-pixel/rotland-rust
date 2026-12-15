//! Factions & diplomacy tab inside the region map side panel.

use engine::egui::{self, vec2, Align, Color32, Layout, RichText, Sense, Stroke};
use game::region::{RegionOrder, RegionState};

use super::panel::choice_button;
use super::state::{FactionColor, RegionUiState, COL_PLAYER, TEXT_CREAM, TEXT_MUTED};

const DIPLOMACY_ACTIONS: [(&str, &str); 4] = [
    ("truce", "Truce"),
    ("trade", "Trade pact"),
    ("tribute", "Pay tribute"),
    ("war", "Declare war"),
];

/// Draws one row per faction with relation, open tribute demand, and diplomacy buttons.
pub(super) fn draw_factions_panel(
    ui: &mut egui::Ui,
    state: &RegionState,
    ui_state: &RegionUiState,
    factions: &[FactionColor],
) -> Option<RegionOrder> {
    let mut order = None;
    ui.label(RichText::new("Rival Factions").size(16.0).strong().color(TEXT_CREAM));
    ui.add_space(6.0);

    if factions.is_empty() {
        ui.label(RichText::new("No factions found.").size(13.0).color(TEXT_MUTED));
        return None;
    }

    for (idx, f) in factions.iter().enumerate() {
        if idx > 0 {
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
        }

        let relation = state
            .relations
            .get(&f.id)
            .map_or("neutral", String::as_str);
        let demand = state.tribute_demands.get(&f.id).copied().unwrap_or(0.0);

        ui.horizontal(|ui| {
            let (swatch, _) = ui.allocate_exact_size(vec2(11.0, 11.0), Sense::hover());
            ui.painter().circle(
                swatch.center(),
                5.0,
                Color32::from_rgb(f.rgb[0], f.rgb[1], f.rgb[2]),
                Stroke::new(1.0, Color32::from_rgb(20, 18, 15)),
            );
            ui.label(RichText::new(&f.name).size(14.5).strong().color(TEXT_CREAM));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let (rel_label, rel_col) = relation_style(relation);
                ui.label(RichText::new(rel_label).size(13.0).strong().color(rel_col));
            });
        });

        if demand > 0.0 {
            ui.label(
                RichText::new(format!("Tribute demand: {demand:.0} food"))
                    .size(12.5)
                    .color(Color32::from_rgb(240, 168, 78)),
            );
        } else {
            ui.label(
                RichText::new("Tribute demand: none")
                    .size(12.5)
                    .color(TEXT_MUTED),
            );
        }

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(5.0, 5.0);
            for (action, label) in DIPLOMACY_ACTIONS {
                if ui.add(choice_button(label, false)).clicked() {
                    order = Some(RegionOrder::Diplomacy {
                        faction: f.id.clone(),
                        action: action.to_string(),
                    });
                }
            }
        });

        if let Some((err_id, msg)) = &ui_state.order_error
            && err_id == &f.id
        {
            ui.add_space(4.0);
            ui.label(RichText::new(msg).size(12.5).color(Color32::from_rgb(232, 82, 76)));
        }
    }

    order
}

fn relation_style(relation: &str) -> (&str, Color32) {
    match relation {
        "war" => ("War", Color32::from_rgb(235, 95, 85)),
        "truce" => ("Truce", Color32::from_rgb(230, 198, 106)),
        "trade" => ("Trade pact", COL_PLAYER),
        "neutral" => ("Neutral", TEXT_MUTED),
        other => (other, TEXT_CREAM),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relation_style_formats_known_and_unknown() {
        assert_eq!(relation_style("war").0, "War");
        assert_eq!(relation_style("truce").0, "Truce");
        assert_eq!(relation_style("trade").0, "Trade pact");
        assert_eq!(relation_style("neutral").0, "Neutral");
        assert_eq!(relation_style("allied").0, "allied");
    }
}
