//! Job Board screen (camp side): one board with three tabs.
//! Quick Bounties = the bounty list, Field Contracts = the guild task column,
//! Radio Distress = the rescue calls (new).

mod radio_ui;
mod tabs;
#[cfg(test)]
mod tests;

use engine::egui::{self, Color32, RichText};

use super::action::CampAction;
use super::draw::guild::draw_tasks_column;
use super::draw_bounties::draw_bounties;
use super::state::CampUiState;
use super::view::CampView;

pub use radio_ui::draw_radio;
pub use tabs::{DistressRow, DistressTabInfo, JobTab};

/// Field tab column height: same as the bounty lists on the Quick tab.
const FIELD_HEIGHT: f32 = 380.0; // new: DECISIONS 2026-12-05 (same list height as the bounty lists)

/// Draws the Job Board: a tab row, then the active tab.
/// Returns an action if a button was clicked this frame.
pub fn draw_jobs(ui: &mut egui::Ui, state: &mut CampUiState, view: &CampView) -> Option<CampAction> {
    ui.horizontal(|ui| {
        for tab in JobTab::ALL {
            let is_active = state.job_tab == tab;
            let color = if is_active {
                Color32::from_rgb(143, 194, 74)
            } else {
                Color32::from_rgb(180, 185, 190)
            };
            let btn = egui::Button::new(RichText::new(tab.label()).size(14.0).color(color));
            if ui.add(btn).clicked() {
                state.job_tab = tab;
            }
        }
    });
    ui.add_space(10.0);
    ui.separator();
    ui.add_space(10.0);

    let tab = state.job_tab;
    match tab {
        JobTab::Quick => draw_bounties(ui, state, view),
        JobTab::Field => draw_field(ui, state, view),
        JobTab::Radio => draw_radio(ui, state, &view.distress),
    }
}

/// Field Contracts: the guild task column (same widget as before on the Guild screen).
fn draw_field(ui: &mut egui::Ui, state: &mut CampUiState, view: &CampView) -> Option<CampAction> {
    let Some(guild) = view.guild() else {
        ui.label("Guild records are not available.");
        return None;
    };
    draw_tasks_column(ui, guild, view.inventory, state, FIELD_HEIGHT).map(CampAction::Guild)
}
