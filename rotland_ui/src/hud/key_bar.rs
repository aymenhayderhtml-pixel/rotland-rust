//! Key help strip showing active key bindings.
//!
//! Port of Godot C# `scripts/UI/KeyBar.cs`:
//! Bottom-right strip above ammo counter, displaying current keybinds.

use engine::egui::{self, pos2, Align2, Color32, FontId, Rect};
use super::layout;
use super::text::{draw_outline_text, text_rect};

/// Draws the key help strip in the bottom-right corner; `lift` is px above the bottom edge of its text.
pub fn draw_key_bar(painter: &egui::Painter, screen: &Rect, key_help: Option<&str>, lift: f32, scale: f32) {
    let Some(text) = key_help else { return };
    if text.is_empty() {
        return;
    }
    let at = pos2(screen.max.x - 16.0 * scale, screen.max.y - lift * scale);
    let font = FontId::proportional(15.0 * scale);
    layout::note("key_help", text_rect(painter, at, Align2::RIGHT_BOTTOM, text, font.clone()));
    draw_outline_text(
        painter,
        at,
        Align2::RIGHT_BOTTOM,
        text,
        font,
        Color32::from_rgba_unmultiplied(255, 255, 255, 217),
    );
}
