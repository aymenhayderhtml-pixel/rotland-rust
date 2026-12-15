//! The reclaim HUD line while the player is inside an overrun town (V10 P3 RF):
//! `Reclaim: 7/12 zombies, nest: alive`.

use engine::egui;
use glam::Vec3;

use crate::app::state::PlaySide;

/// Draws the reclaim line while inside an overrun town that is not freed yet.
pub fn draw(ctx: &egui::Context, play: &PlaySide, player: Vec3) {
    let Some(line) = line(play, player) else {
        return;
    };
    let scale = (ctx.content_rect().height() / 720.0).clamp(0.75, 2.0); // new: DECISIONS 2026-12-11 (HUD scale like the job tracker)
    egui::Area::new(egui::Id::unique("rotland_reclaim_hud"))
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::LEFT_TOP, egui::vec2(16.0 * scale, 46.0 * scale))
        .interactable(false)
        .show(ctx, |ui| {
            ui.label(
                egui::RichText::new(line)
                    .size(16.0 * scale)
                    .color(egui::Color32::from_rgb(214, 232, 190)),
            );
        });
}

/// The line text, or None outside an overrun, not yet freed town.
pub fn line(play: &PlaySide, player: Vec3) -> Option<String> {
    let cfg = play.reclaim.cfg()?;
    let town = play.reclaim.town_at(player)?;
    let overrun = play.play.as_ref()?.camp.living.is_overrun(&town.id);
    if play.reclaim.is_reclaimed(&town.id) || !overrun {
        return None;
    }
    let kills = play.reclaim.kills(&town.id);
    Some(cfg.hud_line(kills, play.nests.alive_in_town(&town.id)))
}
