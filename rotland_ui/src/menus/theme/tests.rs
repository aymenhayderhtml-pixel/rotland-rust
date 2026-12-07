//! Unit tests for the menu theme's scaling and style scoping.

use super::palette::{MAX_SCALE, MIN_SCALE};
use super::*;

#[test]
fn ui_scale_tracks_screen_height_and_clamps() {
    assert!((ui_scale(720.0) - 1.0).abs() < 1e-4);
    assert!((ui_scale(1080.0) - 1.5).abs() < 1e-4);
    assert!((ui_scale(1440.0) - MAX_SCALE).abs() < 1e-4);
    assert!((ui_scale(400.0) - MIN_SCALE).abs() < 1e-4);
    assert!((ui_scale(0.0) - 1.0).abs() < 1e-4);
}

#[test]
fn with_menu_style_restores_previous_style() {
    let ctx = engine::egui::Context::default();
    let before = ctx.global_style();

    let inside_panel_fill = with_menu_style(&ctx, 1.0, || ctx.global_style().visuals.panel_fill);
    let after = ctx.global_style();

    assert_eq!(inside_panel_fill, PANEL_BG);
    assert_eq!(before.visuals.panel_fill, after.visuals.panel_fill);
    assert_eq!(before.spacing.item_spacing, after.spacing.item_spacing);
}
