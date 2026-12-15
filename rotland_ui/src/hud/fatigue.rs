//! Fatigue bar under the food and water bars (V10 W8 S7).

use egui::{Color32, Painter, Rect, pos2, vec2};

/// Draws the fatigue bar; `value` is fatigue 0..=1 (None hides it).
pub fn draw_fatigue_bar(painter: &Painter, screen: &Rect, value: Option<f32>, scale: f32) {
    let Some(frac) = value else { return };
    let frac = frac.clamp(0.0, 1.0);
    let rect = Rect::from_min_size(
        pos2(screen.min.x + 72.0 * scale, screen.max.y - 56.0 * scale),
        vec2(204.0 * scale, 10.0 * scale),
    );
    super::layout::note("fatigue", rect);
    painter.rect_filled(rect, 3.0 * scale, Color32::from_rgb(30, 30, 40));
    let fill = Rect::from_min_size(rect.min, vec2(rect.width() * frac, rect.height()));
    painter.rect_filled(fill, 3.0 * scale, Color32::from_rgb(120, 110, 200));
}
