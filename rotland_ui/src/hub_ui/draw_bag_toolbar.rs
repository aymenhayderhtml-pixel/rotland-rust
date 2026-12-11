//! The bag toolbar (V10 P5): Sort, Quick-stack, a search box and three loadout buttons.
//! Left-click a filled loadout to equip it; right-click (or click an empty one) to save.

use engine::egui::{self, Button, TextEdit};

use super::action::HubAction;
use super::bag_tools::{BagTool, LOADOUT_SLOTS};
use super::state::HubUiState;

/// Draws the toolbar row. Returns the button the player pressed, if any.
pub fn draw_bag_toolbar(ui: &mut egui::Ui, state: &mut HubUiState) -> Option<HubAction> {
    let mut action = None;
    ui.horizontal(|ui| {
        if ui.add(Button::new("Sort")).on_hover_text("Sort by type, then name").clicked() {
            action = Some(HubAction::BagTool(BagTool::Sort));
        }
        let quick = Button::new("Quick-stack");
        if ui
            .add(quick)
            .on_hover_text("Move bag items the open chest already holds into it")
            .clicked()
        {
            action = Some(HubAction::BagTool(BagTool::QuickStack));
        }
        ui.add(
            TextEdit::singleline(&mut state.bag_search)
                .hint_text("Search")
                .desired_width(110.0),
        );
    });
    ui.horizontal(|ui| {
        for i in 0..LOADOUT_SLOTS {
            let filled = state.loadouts.get(i).is_some();
            let label = if filled { format!("Load {}", i + 1) } else { format!("Save {}", i + 1) };
            let response = ui
                .add(Button::new(label))
                .on_hover_text("Click: equip this loadout. Right-click: save hotbar and worn items here.");
            if response.secondary_clicked() || (response.clicked() && !filled) {
                action = Some(HubAction::BagTool(BagTool::SaveLoadout(i)));
            } else if response.clicked() {
                action = Some(HubAction::BagTool(BagTool::ApplyLoadout(i)));
            }
        }
    });
    action
}
