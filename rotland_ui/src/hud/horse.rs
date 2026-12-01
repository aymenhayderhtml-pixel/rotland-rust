//! Horse HUD (R51-06b): the trust bar under the centre prompt while a wild horse is near, and the
//! tamed horse's strip above the dog strip at the bottom left.

use engine::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect};

use super::config::parse_hex_color;
use super::text::draw_outline_text;

/// Trust of the wild horse the player is near: trust out of 100 and the feeds so far.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HorseTrustHudInfo {
    pub trust: f32,
    pub feeds: u32,
    pub feeds_needed: u32,
}

/// The tamed horse's name and what it does now ("Follow" or "Stay").
#[derive(Debug, Clone, PartialEq)]
pub struct TamedHorseHudInfo {
    pub name: String,
    pub mode: String,
}

/// Trust bar centred under the screen centre, above the prompt line.
pub fn draw_horse_trust(painter: &egui::Painter, screen: &Rect, info: Option<&HorseTrustHudInfo>, scale: f32) {
    let Some(t) = info else { return };
    let frac = (t.trust / 100.0).clamp(0.0, 1.0);
    let bar_bg = parse_hex_color("#0c0c0ee6");
    let fill = Color32::from_rgb(230, 190, 80);
    let width = 200.0 * scale;
    let top = screen.center().y + 12.0 * scale;
    let height = 15.0 * scale;
    let bar = Rect::from_min_size(pos2(screen.center().x - width / 2.0, top), vec2(width, height));
    painter.rect_filled(bar, 4.0 * scale, bar_bg);
    if frac > 0.0 {
        painter.rect_filled(
            Rect::from_min_size(bar.min, vec2(bar.width() * frac, bar.height())),
            4.0 * scale,
            fill,
        );
    }
    // The label sits on the bar, so it never reaches the prompt or toast line below
    let label = format!("Trust {:.0} of 100  Feeds {} of {}", t.trust.clamp(0.0, 100.0), t.feeds, t.feeds_needed);
    draw_outline_text(
        painter,
        bar.center(),
        Align2::CENTER_CENTER,
        &label,
        FontId::proportional(12.0 * scale),
        Color32::WHITE,
    );
}

/// The tamed horse's strip, above the dog strip (bottom left).
pub fn draw_tamed_horse(painter: &egui::Painter, screen: &Rect, info: Option<&TamedHorseHudInfo>, scale: f32) {
    let Some(h) = info else { return };
    let base_y = screen.max.y - 150.0 * scale;
    let text = format!("Horse: {}  ({})", h.name, h.mode);
    draw_outline_text(
        painter,
        pos2(screen.min.x + 16.0 * scale, base_y),
        Align2::LEFT_TOP,
        &text,
        FontId::proportional(14.0 * scale),
        Color32::WHITE,
    );
}
