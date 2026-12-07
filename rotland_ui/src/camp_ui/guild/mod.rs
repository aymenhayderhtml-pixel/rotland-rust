//! Guild screen module for the camp board UI.
//!
//! Provides the Guild tab: Recruits and Guild Shop (tasks moved to the Job Board).
pub mod layout;
pub mod recruits_ui;
pub mod shop_ui;
pub mod tasks_ui;
#[cfg(test)]
mod tests;
pub use layout::{calc_guild_layout, GuildLayout};
pub use recruits_ui::draw_recruits_column;
pub use shop_ui::draw_shop_column;
pub use tasks_ui::draw_tasks_column;
use engine::egui::{self, Color32, CornerRadius, Frame, Margin, ProgressBar, RichText, Stroke};
use game::guild::GuildManager;
use crate::camp_ui::action::CampAction;
use crate::camp_ui::jobs::JobTab;
use crate::camp_ui::screen::CampScreen;
use crate::camp_ui::state::CampUiState;
use crate::camp_ui::view::CampView;

/// Columns on the Guild screen: recruits and the shop. Tasks live on the Job Board (Field Contracts).
pub const GUILD_COLUMNS: usize = 2;
/// Draws the complete Guild tab contents (rank banner, job board button, two columns).
/// Returns an action if an interaction occurs; the frame sets the real result as the status.
pub fn draw_guild(
    ui: &mut egui::Ui,
    state: &mut CampUiState,
    view: &CampView,
) -> Option<CampAction> {
    let Some(guild) = view.guild() else {
        ui.vertical_centered(|ui| {
            ui.add_space(60.0);
            ui.label(
                RichText::new("Guild Board records are not available.")
                    .size(16.0)
                    .color(Color32::from_rgb(180, 180, 180)),
            );
        });
        return None;
    };
    let rank = guild.current_rank();
    let (curr_threshold, next_threshold) = guild.rank_progress();
    let rep = guild.reputation();
    let player_dollars = view.player_dollars();
    draw_guild_rank_banner(ui, guild, &rank.name, rep, curr_threshold, next_threshold);
    ui.add_space(8.0);
    if ui.button("Open job board (Field Contracts)").clicked() {
        state.job_tab = JobTab::Field;
        state.switch_tab(CampScreen::Bounties);
    }
    ui.add_space(8.0);
    let avail = ui.available_size();
    let layout = calc_guild_layout(avail);
    let column_height = layout.body_height.min(avail.y - 10.0).max(220.0);
    let mut action = None;
    ui.columns(GUILD_COLUMNS, |columns| {
        if let Some(act) =
            draw_recruits_column(&mut columns[0], guild, player_dollars, state, column_height)
        {
            action = Some(act);
        }
        if let Some(act) = draw_shop_column(&mut columns[1], guild, state, view, column_height) {
            action = Some(act);
        }
    });
    // The frame applies the action and sets the real result (with display names) as the status.
    action.map(CampAction::Guild)
}

/// The rank banner: rank name, reputation, progress to the next rank, shop tier and recruit slots.
fn draw_guild_rank_banner(
    ui: &mut egui::Ui,
    guild: &GuildManager,
    rank_name: &str,
    rep: i32,
    curr_threshold: i32,
    next_threshold: Option<i32>,
) {
    Frame::NONE
        .fill(Color32::from_rgb(18, 20, 24))
        .inner_margin(Margin::same(10))
        .corner_radius(CornerRadius::same(6))
        .stroke(Stroke::new(1.0, Color32::from_rgb(60, 65, 71)))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Rank: {}", rank_name))
                        .size(16.0)
                        .color(Color32::from_rgb(255, 204, 102))
                        .strong(),
                );
                ui.add_space(8.0);
                ui.label(
                    RichText::new(format!("({rep} Rep)"))
                        .size(14.0)
                        .color(Color32::from_rgb(220, 220, 220)),
                );
                ui.add_space(16.0);
                if let Some(next_rep) = next_threshold {
                    let range = (next_rep - curr_threshold).max(1) as f32;
                    let progress = (rep - curr_threshold).max(0) as f32;
                    let ratio = (progress / range).clamp(0.0, 1.0);
                    ui.add(
                        ProgressBar::new(ratio)
                            .desired_width(220.0)
                            .text(format!("{rep}/{next_rep} Rep to next rank"))
                            .animate(false),
                    );
                } else {
                    ui.label(
                        RichText::new("Max Rank Achieved")
                            .size(13.0)
                            .color(Color32::from_rgb(143, 194, 74))
                            .strong(),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "Shop Tier: {} | Recruit Slots: {}",
                            guild.shop_tier(),
                            guild.max_recruits()
                        ))
                        .size(13.0)
                        .color(Color32::from_rgb(180, 185, 190)),
                    );
                });
            });
        });
}
