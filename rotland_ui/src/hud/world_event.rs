//! V10 W6 W5: the curveball world-event banner.
//!
//! A short centre-top banner when an event starts ("Acid Rain" and one line about it),
//! drawn under the region banner with a fade in and out.

use engine::egui::{self, pos2, Align2, Color32, FontId, Rect};

use super::text::draw_outline_text;

const BANNER_TOP_Y: f32 = 182.0; // new: DECISIONS 2026-12-10
const TITLE_FONT_SIZE: f32 = 22.0; // new: DECISIONS 2026-12-10
const LINE_OFFSET_Y: f32 = 27.0; // new: DECISIONS 2026-12-10
const LINE_FONT_SIZE: f32 = 16.0; // new: DECISIONS 2026-12-10

/// Display payload for the world-event banner.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldEventBannerInfo {
    pub title: String,
    pub line: String,
    pub alpha: f32,
}

/// Draws the world-event banner when one is active.
pub fn draw_world_event_banner(
    painter: &egui::Painter,
    screen: &Rect,
    banner: Option<&WorldEventBannerInfo>,
    scale: f32,
) {
    let Some(info) = banner else {
        return;
    };
    let alpha = (info.alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    if alpha == 0 {
        return;
    }
    let cx = screen.center().x;
    let y = screen.min.y + BANNER_TOP_Y * scale;
    let title_color = Color32::from_rgba_unmultiplied(255, 196, 96, alpha);
    draw_outline_text(
        painter,
        pos2(cx, y),
        Align2::CENTER_TOP,
        &info.title,
        FontId::proportional(TITLE_FONT_SIZE * scale),
        title_color,
    );
    let line_color = Color32::from_rgba_unmultiplied(214, 232, 190, alpha);
    draw_outline_text(
        painter,
        pos2(cx, y + LINE_OFFSET_Y * scale),
        Align2::CENTER_TOP,
        &info.line,
        FontId::proportional(LINE_FONT_SIZE * scale),
        line_color,
    );
}
