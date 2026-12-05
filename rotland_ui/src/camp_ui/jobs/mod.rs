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

/// Smallest Field list height: the same as the bounty lists on the Quick tab.
const FIELD_MIN_HEIGHT: f32 = 380.0; // new: DECISIONS 2026-12-05 (same list height as the bounty lists)
/// Screen height that the Job Board panel does not give to the Field list: title, tabs, status,
/// Close button and margins (R60-11; the list takes the rest and scrolls).
const FIELD_CHROME_HEIGHT: f32 = 300.0; // new: DECISIONS 2026-12-05 (measured in the 1920x980 pictures)

/// Pure: the Field list height for a screen of the given height (R60-11).
pub fn field_list_height(screen_height: f32) -> f32 {
    (screen_height - FIELD_CHROME_HEIGHT).max(FIELD_MIN_HEIGHT)
}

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
    let list_height = field_list_height(ui.ctx().content_rect().height());
    draw_tasks_column(ui, guild, view.inventory, state, list_height).map(CampAction::Guild)
}

#[cfg(test)]
mod job_fix_tests {
    use super::{FIELD_MIN_HEIGHT, field_list_height};

    #[test]
    fn job_fix_field_list_uses_the_free_height() {
        assert_eq!(field_list_height(980.0), 680.0);
        assert!(field_list_height(1200.0) > field_list_height(980.0));
    }

    #[test]
    fn job_fix_field_list_never_drops_below_the_minimum() {
        assert_eq!(field_list_height(400.0), FIELD_MIN_HEIGHT);
    }
}
