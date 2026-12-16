//! Full-screen region map screen (v3 W2): territory map + holding orders side panel.

mod factions;
mod map;
mod panel;
mod state;
mod war_log;

use engine::egui::{self, vec2, Align, Color32, Frame, Id, Key, Layout, Margin, Order, RichText, Stroke};
use game::adapt::Variant;
use game::region::{RegionConfig, RegionState};

pub use state::{FactionColor, LeaderOption, RegionTab, RegionUiOut, RegionUiState, WarLogEntry};
use state::{BG_BACKDROP, BORDER_BRASS, TEXT_CREAM, TEXT_MUTED};

/// Draws the full-screen REGION MAP overlay when open, returning close/order requests.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    ctx: &egui::Context,
    cfg: &RegionConfig,
    state: &RegionState,
    ui_state: &mut RegionUiState,
    player_xz: [f32; 2],
    survivors: &[LeaderOption],
    factions: &[FactionColor],
    adapt_weights: Option<&[(Variant, f32)]>,
    war_log: &[WarLogEntry],
    burning: &[&str],
) -> RegionUiOut {
    let mut out = RegionUiOut::default();
    if ctx.input(|i| i.key_pressed(Key::Escape)) {
        out.close = true;
    }

    if ui_state.selected.is_none() {
        ui_state.selected = state
            .territory_at(cfg, player_xz[0], player_xz[1])
            .map(|t| t.id.clone())
            .or_else(|| cfg.territories.first().map(|t| t.id.clone()));
    }

    let screen = ctx.content_rect();
    egui::Area::new(Id::unique("rotland_region_map"))
        .fixed_pos(screen.min)
        .order(Order::Foreground)
        .show(ctx, |ui| {
            Frame::NONE
                .fill(BG_BACKDROP)
                .inner_margin(Margin::same(16))
                .show(ui, |ui| {
                    let inner_w = (screen.width() - 32.0).max(320.0);
                    let inner_h = (screen.height() - 32.0).max(240.0);
                    ui.set_min_size(vec2(inner_w, inner_h));
                    ui.set_max_size(vec2(inner_w, inner_h));

                    if draw_header(ui, cfg, state, player_xz) {
                        out.close = true;
                    }
                    ui.add_space(10.0);

                    let avail = ui.available_size();
                    let side_w = (avail.x * 0.30).clamp(260.0, 360.0);
                    let map_w = (avail.x - side_w - 12.0).max(240.0);

                    ui.horizontal(|ui| {
                        // ui.vertical: the row is horizontal, so the canvas and legend need their own column.
                        ui.allocate_ui(vec2(map_w, avail.y), |ui| {
                            ui.vertical(|ui| {
                                map::draw_map_canvas(
                                    ui, cfg, state, ui_state, player_xz, factions, burning,
                                );
                            });
                        });
                        ui.add_space(12.0);
                        ui.allocate_ui(vec2(side_w, avail.y), |ui| {
                            ui.vertical(|ui| {
                                out.order = panel::draw_side_panel(
                                    ui,
                                    cfg,
                                    state,
                                    ui_state,
                                    survivors,
                                    factions,
                                    adapt_weights,
                                    war_log,
                                    burning,
                                );
                            });
                        });
                    });
                });
        });

    out
}

fn draw_header(
    ui: &mut egui::Ui,
    cfg: &RegionConfig,
    state: &RegionState,
    player_xz: [f32; 2],
) -> bool {
    let mut close = false;
    let here = state
        .territory_at(cfg, player_xz[0], player_xz[1])
        .and_then(|t| cfg.territory(&t.id))
        .map_or("Wilderness", |d| d.name.as_str());

    ui.horizontal(|ui| {
        ui.label(RichText::new("REGION MAP").size(20.0).strong().color(TEXT_CREAM));
        ui.add_space(12.0);
        ui.label(
            RichText::new(format!("Day {}  |  You are in: {here}", state.day))
                .size(13.5)
                .color(TEXT_MUTED),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let btn = egui::Button::new(
                RichText::new("Close (Esc / F7)").size(13.0).color(TEXT_CREAM),
            )
            .fill(Color32::from_rgb(54, 46, 36))
            .stroke(Stroke::new(1.0, BORDER_BRASS));
            if ui.add(btn).clicked() {
                close = true;
            }
        });
    });
    close
}
