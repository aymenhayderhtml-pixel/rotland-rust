//! Menu egui `Style` construction and scoped application.

use std::sync::Arc;

use engine::egui::style::TextStyle;
use engine::egui::{
    self, FontFamily, FontId, Stroke, Style, Visuals, vec2,
};

use super::palette::{
    ACCENT, ACCENT_HOVER, BORDER, BTN_ACTIVE, BTN_BG, BTN_HOVER, CARD_BG, CONTROL_BG,
    CORNER_CONTROL, CORNER_PANEL, DANGER_HOVER, EXTREME_BG, FONT_BODY, FONT_BUTTON, FONT_HEADING,
    FONT_HELP, PANEL_BG, TEXT_MUTED, TEXT_PRIMARY,
};
use super::scale::radius;

struct StyleGuard<'a> {
    ctx: &'a egui::Context,
    previous: Arc<Style>,
}

impl Drop for StyleGuard<'_> {
    fn drop(&mut self) {
        self.ctx.set_global_style(Arc::clone(&self.previous));
    }
}

/// Applies the menu `Style` to `ctx` only for the duration of `f`, restoring the previous style afterward.
pub fn with_menu_style<R>(ctx: &egui::Context, scale: f32, f: impl FnOnce() -> R) -> R {
    let previous = ctx.global_style();
    let style = build_menu_style(&previous, scale);
    ctx.set_global_style(style);
    let _guard = StyleGuard { ctx, previous };
    f()
}

fn build_menu_style(base: &Style, scale: f32) -> Style {
    let mut style = base.clone();
    style.visuals = menu_visuals(scale);
    menu_spacing(&mut style, scale);
    menu_text_styles(&mut style, scale);
    style
}

/// Dark menu visuals with Rotland's palette applied.
fn menu_visuals(scale: f32) -> Visuals {
    let mut visuals = Visuals::dark();

    visuals.override_text_color = Some(TEXT_PRIMARY);
    visuals.weak_text_color = Some(TEXT_MUTED);
    visuals.warn_fg_color = ACCENT;
    visuals.error_fg_color = DANGER_HOVER;
    visuals.hyperlink_color = ACCENT_HOVER;
    visuals.panel_fill = PANEL_BG;
    visuals.window_fill = PANEL_BG;
    visuals.window_stroke = Stroke::new(1.0, BORDER);
    visuals.window_corner_radius = radius(CORNER_PANEL, scale);
    visuals.menu_corner_radius = radius(CORNER_CONTROL, scale);
    visuals.extreme_bg_color = EXTREME_BG;
    visuals.faint_bg_color = CARD_BG;
    visuals.slider_trailing_fill = true;

    visuals.selection.bg_fill = ACCENT;
    visuals.selection.stroke = Stroke::new(1.5, TEXT_PRIMARY);

    let ctrl_radius = radius(CORNER_CONTROL, scale);
    visuals.widgets.noninteractive.bg_fill = PANEL_BG;
    visuals.widgets.noninteractive.weak_bg_fill = PANEL_BG;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    visuals.widgets.noninteractive.corner_radius = ctrl_radius;

    visuals.widgets.inactive.bg_fill = CONTROL_BG;
    visuals.widgets.inactive.weak_bg_fill = BTN_BG;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.2, TEXT_PRIMARY);
    visuals.widgets.inactive.corner_radius = ctrl_radius;

    visuals.widgets.hovered.bg_fill = BTN_HOVER;
    visuals.widgets.hovered.weak_bg_fill = BTN_HOVER;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.2, ACCENT);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.5, TEXT_PRIMARY);
    visuals.widgets.hovered.corner_radius = ctrl_radius;
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = BTN_ACTIVE;
    visuals.widgets.active.weak_bg_fill = BTN_ACTIVE;
    visuals.widgets.active.bg_stroke = Stroke::new(1.5, ACCENT_HOVER);
    visuals.widgets.active.fg_stroke = Stroke::new(1.8, TEXT_PRIMARY);
    visuals.widgets.active.corner_radius = ctrl_radius;
    visuals.widgets.active.expansion = 0.0;

    visuals.widgets.open.bg_fill = BTN_HOVER;
    visuals.widgets.open.weak_bg_fill = BTN_HOVER;
    visuals.widgets.open.bg_stroke = Stroke::new(1.2, ACCENT);
    visuals.widgets.open.fg_stroke = Stroke::new(1.5, TEXT_PRIMARY);
    visuals.widgets.open.corner_radius = ctrl_radius;

    visuals
}

/// Menu spacing values, scaled for the current window.
fn menu_spacing(style: &mut Style, scale: f32) {
    style.spacing.item_spacing = vec2(10.0 * scale, 8.0 * scale); // new: DECISIONS 2026-11-21
    style.spacing.button_padding = vec2(12.0 * scale, 6.0 * scale); // new: DECISIONS 2026-11-21
    style.spacing.slider_width = 185.0 * scale; // new: DECISIONS 2026-11-21
    style.spacing.slider_rail_height = 6.0 * scale; // new: DECISIONS 2026-11-21
    style.spacing.combo_width = 160.0 * scale; // new: DECISIONS 2026-11-21
    style.spacing.icon_width = 18.0 * scale; // new: DECISIONS 2026-11-21
    style.spacing.icon_width_inner = 10.0 * scale; // new: DECISIONS 2026-11-21
    style.spacing.interact_size = vec2(40.0 * scale, 24.0 * scale); // new: DECISIONS 2026-11-21
}

/// Menu text sizes, scaled for the current window.
fn menu_text_styles(style: &mut Style, scale: f32) {
    style.text_styles.insert(
        TextStyle::Heading,
        FontId::new(FONT_HEADING * scale, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Body,
        FontId::new(FONT_BODY * scale, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Button,
        FontId::new(FONT_BUTTON * scale, FontFamily::Proportional),
    );
    style.text_styles.insert(
        TextStyle::Small,
        FontId::new(FONT_HELP * scale, FontFamily::Proportional),
    );
}
