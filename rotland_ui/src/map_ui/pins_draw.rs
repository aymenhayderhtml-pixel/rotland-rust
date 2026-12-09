//! Map icon and overlay layer rendering for towns (looted), traders, the mine, and custom pins.

use engine::egui::{self, vec2, Align2, Color32, FontId, Pos2, Rect, Stroke, StrokeKind};
use glam::Vec2;

use super::draw_icons::{draw_mine_shop_icon, draw_town_icon};
use super::state::MapUiState;
use super::view::MapView;

/// Draws a town icon, dimming it and adding "(Looted)" when marked looted.
pub fn draw_town_marker(painter: &egui::Painter, at: Pos2, name: &str, looted: bool) {
    if !looted {
        draw_town_icon(painter, at, name);
        return;
    }
    let dim_col = Color32::from_rgb(135, 138, 142);
    let outline = Color32::from_rgba_premultiplied(
        game::OUTLINE_COLOR[0],
        game::OUTLINE_COLOR[1],
        game::OUTLINE_COLOR[2],
        game::OUTLINE_COLOR[3],
    );
    let marker_rect = Rect::from_center_size(at, vec2(8.0, 8.0));
    painter.rect(marker_rect, 0.0, dim_col, Stroke::new(1.5, outline), StrokeKind::Outside);
    let label = format!("{name} (Looted)");
    let label_pos = at + vec2(0.0, -14.0);
    painter.text(
        label_pos + vec2(1.0, 1.0),
        Align2::CENTER_CENTER,
        &label,
        FontId::proportional(14.0),
        Color32::from_black_alpha(220),
    );
    painter.text(label_pos, Align2::CENTER_CENTER, &label, FontId::proportional(14.0), dim_col);
}

/// Draws a small corner check badge on a building marked as looted.
pub(super) fn draw_looted_badge(painter: &egui::Painter, at: Pos2) {
    let badge = at + vec2(8.0, -8.0);
    painter.circle_filled(badge, 4.5, Color32::from_rgb(70, 140, 85));
    painter.line_segment(
        [badge + vec2(-2.2, 0.0), badge + vec2(-0.4, 2.0)],
        Stroke::new(1.4, Color32::WHITE),
    );
    painter.line_segment(
        [badge + vec2(-0.4, 2.0), badge + vec2(2.6, -2.0)],
        Stroke::new(1.4, Color32::WHITE),
    );
}

/// Draws a custom player pin (teardrop head + stem + short label) at screen position `at`.
pub fn draw_pin_icon(
    painter: &egui::Painter,
    at: Pos2,
    color: game::PinColor,
    label: &str,
) {
    let [r, g, b] = color.rgb();
    let fill = Color32::from_rgb(r, g, b);
    let outline = Color32::from_rgb(18, 20, 24);
    let head = at + vec2(0.0, -8.0);
    let stem = vec![head + vec2(-4.5, 2.0), head + vec2(4.5, 2.0), at];
    painter.add(egui::Shape::convex_polygon(stem, fill, Stroke::new(1.2, outline)));
    painter.circle(head, 6.5, fill, Stroke::new(1.5, outline));
    painter.circle_filled(head, 2.2, Color32::WHITE);

    if !label.is_empty() {
        let text_pos = at + vec2(0.0, 4.0);
        painter.text(
            text_pos + vec2(1.0, 1.0),
            Align2::CENTER_TOP,
            label,
            FontId::proportional(12.0),
            Color32::from_black_alpha(225),
        );
        painter.text(text_pos, Align2::CENTER_TOP, label, FontId::proportional(12.0), fill);
    }
}

/// Draws a trader marker on the big map.
pub fn draw_trader_icon(painter: &egui::Painter, at: Pos2, label: &str) {
    let fill = Color32::from_rgb(65, 190, 145);
    let outline = Color32::from_rgb(18, 22, 24);
    let r = Rect::from_center_size(at, vec2(13.0, 13.0));
    painter.rect(r, 3.0, fill, Stroke::new(1.5, outline), StrokeKind::Outside);
    painter.text(at, Align2::CENTER_CENTER, "$", FontId::monospace(11.0), outline);
    let text_pos = at + vec2(0.0, 11.0);
    painter.text(
        text_pos + vec2(1.0, 1.0),
        Align2::CENTER_TOP,
        label,
        FontId::proportional(11.0),
        Color32::from_black_alpha(220),
    );
    painter.text(text_pos, Align2::CENTER_TOP, label, FontId::proportional(11.0), fill);
}

/// Draws the mine entrance marker on the big map.
pub fn draw_mine_icon(painter: &egui::Painter, at: Pos2) {
    let fill = Color32::from_rgb(205, 155, 70);
    let outline = Color32::from_rgb(22, 20, 18);
    let diamond = vec![
        at + vec2(0.0, -9.0),
        at + vec2(9.0, 0.0),
        at + vec2(0.0, 9.0),
        at + vec2(-9.0, 0.0),
    ];
    painter.add(egui::Shape::convex_polygon(diamond, fill, Stroke::new(1.5, outline)));
    let text_pos = at + vec2(0.0, -13.0);
    painter.text(
        text_pos + vec2(1.0, 1.0),
        Align2::CENTER_BOTTOM,
        "Mine",
        FontId::proportional(12.0),
        Color32::from_black_alpha(220),
    );
    painter.text(text_pos, Align2::CENTER_BOTTOM, "Mine", FontId::proportional(12.0), fill);
}

/// Draws toggleable Traders, Mine, and custom Pins layers on the big map.
pub(super) fn draw_pin_and_poi_layers(
    painter: &egui::Painter,
    state: &MapUiState,
    view: &MapView<'_>,
    rect: Rect,
    to_screen_pos: &impl Fn(Vec2) -> Pos2,
) {
    let layers = view.map_pins.layers;

    if layers.mine
        && let Some(site) = view.generator.and_then(|g| g.mine_site())
    {
        let at = to_screen_pos(Vec2::new(site.origin.x, site.origin.z));
        if rect.expand(36.0).contains(at) {
            draw_mine_icon(painter, at);
        }
    }

    if layers.traders {
        if let Some(world_gen) = view.generator {
            for site in world_gen.settlements() {
                let local = site.local(state.trader_stall_offset.x, 0.0, state.trader_stall_offset.y);
                let world_xz = Vec2::new(site.center.x + local.x, site.center.z + local.z);
                let at = to_screen_pos(world_xz);
                if rect.expand(36.0).contains(at) {
                    draw_trader_icon(painter, at, "Trader");
                }
            }
            for town in world_gen.towns() {
                if let Some(lot) = town.gun_shop_lot() {
                    let at = to_screen_pos(lot.pos);
                    if rect.expand(36.0).contains(at) {
                        draw_trader_icon(painter, at, "Gunsmith");
                    }
                }
            }
        }
        if let Some((pos, label)) = view.mine_shop {
            let at = to_screen_pos(pos);
            if rect.expand(36.0).contains(at) {
                draw_mine_shop_icon(painter, at, label);
            }
        }
    }

    if layers.pins {
        for pin in &view.map_pins.pins {
            let at = to_screen_pos(pin.position);
            if rect.expand(48.0).contains(at) {
                draw_pin_icon(painter, at, pin.color, &pin.label);
            }
        }
    }
}
