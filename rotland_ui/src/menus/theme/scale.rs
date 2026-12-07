//! Responsive scaling helpers for menu sizes.

use engine::egui::{CornerRadius, Margin};

use super::palette::{BASE_HEIGHT, MAX_SCALE, MIN_SCALE};

/// Computes a responsive UI scale factor from screen height (1.0 at 720p, ~1.5 at 1080p, 1.85 at 1440p).
pub fn ui_scale(screen_height: f32) -> f32 {
    if screen_height <= 0.0 || !screen_height.is_finite() {
        return 1.0;
    }
    (screen_height / BASE_HEIGHT).clamp(MIN_SCALE, MAX_SCALE)
}

/// Scales a corner radius and clamps it to `u8`.
pub fn radius(base: f32, scale: f32) -> CornerRadius {
    CornerRadius::same((base * scale).round().clamp(0.0, f32::from(u8::MAX)) as u8)
}

/// Scales a uniform margin and clamps it to `i8`.
pub fn margin(base: f32, scale: f32) -> Margin {
    Margin::same((base * scale).round().clamp(0.0, f32::from(i8::MAX)) as i8)
}
