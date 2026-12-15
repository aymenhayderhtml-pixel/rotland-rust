//! Clock widget showing day, time and season in the top-right corner.
//!
//! Port of Godot C# `scripts/UI/ClockLabel.cs`.

use engine::egui::{self, pos2, Align2, Color32, FontId, Rect};
use super::text::draw_outline_text;

/// Draws the game clock "Day N · HH:MM · Season" in the top-right corner.
pub fn draw_clock(
    painter: &egui::Painter,
    screen: &Rect,
    hour: f32,
    day: u32,
    season: Option<&str>,
    scale: f32,
) {
    let hours = (hour.floor() as u32) % 24;
    let minutes = ((hour.fract() * 60.0).floor() as u32).min(59);
    let clock_text = match season {
        Some(season) => format!("Day {} · {:02}:{:02} · {}", day, hours, minutes, season),
        None => format!("Day {} · {:02}:{:02}", day, hours, minutes),
    };

    let at = pos2(screen.max.x - 16.0 * scale, screen.min.y + 16.0 * scale);
    let font = FontId::proportional(18.0 * scale);
    super::layout::note("clock", super::text::text_rect(painter, at, Align2::RIGHT_TOP, &clock_text, font.clone()));
    draw_outline_text(painter, at, Align2::RIGHT_TOP, &clock_text, font, Color32::WHITE);
}
