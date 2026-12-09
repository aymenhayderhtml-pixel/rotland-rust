//! egui 0.37 rendering for the Skills tab in the player hub.

use engine::egui;

use super::action::HubAction;
use super::state::HubUiState;
use super::view::HubView;

/// Draws the Skills tab: skill list, XP bars, book boosts, and perk tree.
pub fn draw_skills(
    ui: &mut egui::Ui,
    state: &mut HubUiState,
    view: &HubView,
) -> Option<HubAction> {
    super::skills_tree::draw_skills_tree(ui, state, view)
}
