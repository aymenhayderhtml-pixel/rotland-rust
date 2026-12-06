//! Camp-night HUD panel: calm warning/siege/breach banner below the base-siege alert with an optional wall bar.

#![cfg_attr(not(test), allow(dead_code))] // Wired into hud.rs in R58-07.

use crate::menus::theme;
use engine::egui::{
    self, Align2, Color32, Frame, Margin, Rect, Sense, Stroke, StrokeKind, pos2, vec2,
};

// Base layout metrics at 1280x720, scaled by screen height via `theme::ui_scale`.
// Top right, under the "Day N - hh:mm" clock (clock text ends near y 40; same right margin as the clock).
const PANEL_OFFSET_Y: f32 = 46.0; // new: DECISIONS 2026-12-04
const PANEL_RIGHT_MARGIN: f32 = 16.0; // new: DECISIONS 2026-12-04
const PANEL_PAD_X: f32 = 16.0; // new: DECISIONS 2026-12-04
const PANEL_PAD_Y: f32 = 8.0; // new: DECISIONS 2026-12-04
const BAR_WIDTH: f32 = 180.0; // new: DECISIONS 2026-12-04
const BAR_HEIGHT: f32 = 6.0; // new: DECISIONS 2026-12-04
const BAR_GAP: f32 = 4.0; // new: DECISIONS 2026-12-04
const BAR_INSET: f32 = 1.0; // new: DECISIONS 2026-12-04
const BAR_RADIUS: f32 = 2.0; // new: DECISIONS 2026-12-04
const BAR_MID_FRACTION: f32 = 0.5; // new: DECISIONS 2026-12-04

fn scaled_margin(x: f32, y: f32, scale: f32) -> Margin {
    Margin::symmetric(
        (x * scale).round().clamp(1.0, f32::from(i8::MAX)) as i8,
        (y * scale).round().clamp(1.0, f32::from(i8::MAX)) as i8,
    )
}

fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |ca: u8, cb: u8| (f32::from(ca) + (f32::from(cb) - f32::from(ca)) * t).round() as u8;
    Color32::from_rgba_unmultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

fn health_bar_color(fraction: f32) -> Color32 {
    let t = fraction.clamp(0.0, 1.0);
    if t >= BAR_MID_FRACTION {
        lerp_color(theme::ACCENT_HOVER, theme::SAFE, (t - BAR_MID_FRACTION) / (1.0 - BAR_MID_FRACTION))
    } else {
        lerp_color(theme::DANGER, theme::ACCENT_HOVER, t / BAR_MID_FRACTION)
    }
}

/// Returns the panel edge/accent colour (`DANGER` when in danger, else `ACCENT`).
pub fn panel_edge(danger: bool) -> Color32 {
    if danger { theme::DANGER } else { theme::ACCENT }
}

/// Sanitizes an optional wall fraction: `None` stays `None`, `NaN` becomes `Some(0.0)`, else clamped `0..=1`.
pub fn bar_fraction(f: Option<f32>) -> Option<f32> {
    f.map(|v| if v.is_nan() { 0.0 } else { v.clamp(0.0, 1.0) })
}

/// Panel anchor offset from the top-right corner: right margin and top (both scaled).
pub fn panel_top_right_offset(scale: f32) -> egui::Vec2 {
    vec2(-PANEL_RIGHT_MARGIN * scale, PANEL_OFFSET_Y * scale)
}

/// Draws the camp-night panel top right, under the clock. Draws nothing when `text` is empty.
/// Returns the panel's bottom edge in screen points (`None` when nothing was drawn), so the
/// guild task tracker can sit under it.
pub fn draw_camp_night_panel(
    ctx: &egui::Context,
    text: &str,
    wall_fraction: Option<f32>,
    danger: bool,
    hint: Option<&str>,
) -> Option<f32> {
    if text.is_empty() && hint.is_none_or(str::is_empty) {
        return None;
    }

    let scale = theme::ui_scale(ctx.content_rect().height());
    let edge = panel_edge(danger);
    let bar = bar_fraction(wall_fraction);

    let area = egui::Area::new(egui::Id::unique("rotland_camp_night_panel"))
        .order(egui::Order::Foreground)
        .anchor(Align2::RIGHT_TOP, panel_top_right_offset(scale))
        .interactable(false)
        .show(ctx, |ui| {
            let inner = Frame::NONE
                .fill(theme::PANEL_BG)
                .stroke(Stroke::new(1.0, edge))
                .corner_radius(theme::radius(theme::CORNER_PANEL, scale))
                .inner_margin(scaled_margin(PANEL_PAD_X, PANEL_PAD_Y, scale))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        if !text.is_empty() {
                            let main = egui::RichText::new(text).size(theme::FONT_BODY * scale).color(theme::TEXT_PRIMARY);
                            ui.add(egui::Label::new(main).wrap_mode(egui::TextWrapMode::Extend));
                        }
                        if let Some(h) = hint.filter(|s| !s.is_empty()) {
                            let sub = egui::RichText::new(h).size(theme::FONT_HELP * scale).color(theme::ACCENT);
                            ui.add(egui::Label::new(sub).wrap_mode(egui::TextWrapMode::Extend));
                        }
                        if let Some(frac) = bar {
                            ui.add_space(BAR_GAP * scale);
                            ui.horizontal(|ui| {
                                let lbl = egui::RichText::new("Walls").size(theme::FONT_HELP * scale).color(theme::TEXT_MUTED);
                                ui.add(egui::Label::new(lbl).wrap_mode(egui::TextWrapMode::Extend));
                                draw_thin_wall_bar(ui, frac, health_bar_color(frac), scale);
                            });
                        }
                    });
                });

            theme::paint_top_accent(ui, inner.response.rect, edge, scale);
        });
    Some(area.response.rect.bottom())
}

fn draw_thin_wall_bar(ui: &mut egui::Ui, fraction: f32, fill_color: Color32, scale: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(BAR_WIDTH * scale, BAR_HEIGHT * scale), Sense::hover());
    let painter = ui.painter();
    let r = theme::radius(BAR_RADIUS, scale);
    painter.rect(rect, r, theme::CARD_EMPTY_BG, Stroke::new(1.0, theme::BORDER), StrokeKind::Inside);
    let inset = BAR_INSET * scale;
    let inner_w = (rect.width() - inset * 2.0).max(0.0) * fraction;
    if inner_w > 0.0 {
        let fill_rect = Rect::from_min_max(
            pos2(rect.min.x + inset, rect.min.y + inset),
            pos2(rect.min.x + inset + inner_w, rect.max.y - inset),
        );
        painter.rect_filled(fill_rect, r, fill_color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn night_hud_bar_fraction_handles_none_nan_and_bounds() {
        assert_eq!(bar_fraction(None), None);
        assert_eq!(bar_fraction(Some(f32::NAN)), Some(0.0));
        assert_eq!(bar_fraction(Some(-1.0)), Some(0.0));
        assert_eq!(bar_fraction(Some(0.4)), Some(0.4));
        assert_eq!(bar_fraction(Some(2.0)), Some(1.0));
    }

    #[test]
    fn night_hud_panel_edge_matches_danger() {
        assert_eq!(panel_edge(true), theme::DANGER);
        assert_eq!(panel_edge(false), theme::ACCENT);
    }

    #[test]
    fn night_fix_panel_top_right_under_clock() {
        // Clock text: top 16 px, 18 px font (about 22 px tall) at the right edge, so the panel starts lower.
        assert_eq!(panel_top_right_offset(1.0), vec2(-16.0, 46.0));
        assert_eq!(panel_top_right_offset(1.5), vec2(-24.0, 69.0));
    }

    #[test]
    fn night_hud_panel_draws_cleanly() {
        let ctx = egui::Context::default();
        let cases = [
            ("Siege at nightfall in 8 h", Some(0.7), false),
            ("Walls broken! Zombies in the camp: traders closed", Some(0.0), true),
            ("", None, false),
            ("Zombies at the camp walls", None, true),
        ];
        for (text, wall_fraction, danger) in cases {
            ctx.run_pass(Default::default(), |c| {
                draw_camp_night_panel(c, text, wall_fraction, danger, Some("They are coming from the east gate"));
            })
            .textures_delta
            .clear();
        }
    }
}
