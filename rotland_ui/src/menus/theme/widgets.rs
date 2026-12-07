//! Custom menu widgets: buttons, tabs and status badges.

use engine::egui::{
    self, Align2, Color32, CursorIcon, FontFamily, FontId, Frame, Margin, Rect, Response, Role,
    Sense, Stroke, StrokeKind, Vec2, WidgetInfo, pos2, vec2,
};

use super::palette::{
    ACCENT, ACCENT_HOVER, ACCENT_SUBTLE, BORDER, BTN_ACTIVE, BTN_BG, BTN_DISABLED, BTN_HOVER,
    CORNER_CONTROL, DANGER, DANGER_HOVER, FONT_BODY, FONT_BUTTON, SAFE, SAFE_HOVER, TEXT_DISABLED,
    TEXT_MUTED, TEXT_PRIMARY,
};
use super::scale::radius;

/// Semantic color tone for [`menu_button`].
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ButtonTone {
    Default,
    Primary,
    Safe,
    Danger,
}

/// Wide, left-aligned menu button with a colored left accent bar on hover/focus.
pub fn menu_button(
    ui: &mut egui::Ui,
    label: &str,
    size: Vec2,
    scale: f32,
    tone: ButtonTone,
    enabled: bool,
) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, mut response) = ui.allocate_exact_size(size, sense);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, label));
    if enabled {
        response = response.on_hover_cursor(CursorIcon::PointingHand);
    }

    if ui.is_rect_visible(rect) {
        let hovered = enabled && (response.hovered() || response.has_focus());
        let active = enabled && response.is_pointer_button_down_on();
        paint_menu_button(ui, rect, size, scale, label, tone, enabled, hovered, active);
    }

    response
}

/// Paints a menu button's background, accent bar and label for the current state.
#[allow(clippy::too_many_arguments)]
fn paint_menu_button(
    ui: &egui::Ui,
    rect: Rect,
    size: Vec2,
    scale: f32,
    label: &str,
    tone: ButtonTone,
    enabled: bool,
    hovered: bool,
    active: bool,
) {
    let (accent_rest, accent_hot) = match tone {
        ButtonTone::Default => (Color32::TRANSPARENT, ACCENT),
        ButtonTone::Primary => (ACCENT, ACCENT_HOVER),
        ButtonTone::Safe => (SAFE, SAFE_HOVER),
        ButtonTone::Danger => (DANGER, DANGER_HOVER),
    };

    let bg = if !enabled {
        BTN_DISABLED
    } else if active {
        BTN_ACTIVE
    } else if hovered {
        BTN_HOVER
    } else {
        BTN_BG
    };

    let border_color = if !enabled {
        Color32::from_rgba_premultiplied(21, 23, 25, 90) // new: DECISIONS 2026-11-21
    } else if hovered {
        accent_hot
    } else {
        BORDER
    };

    let text_color = if !enabled {
        TEXT_DISABLED
    } else if tone == ButtonTone::Danger && hovered {
        DANGER_HOVER
    } else {
        TEXT_PRIMARY
    };

    let r = radius(CORNER_CONTROL, scale);
    let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
    painter.rect(rect, r, bg, Stroke::new(1.0, border_color), StrokeKind::Inside);

    let bar_color = if !enabled {
        Color32::TRANSPARENT
    } else if hovered {
        accent_hot
    } else {
        accent_rest
    };
    if bar_color != Color32::TRANSPARENT {
        let bar_w = if hovered { 4.5 * scale } else { 3.0 * scale }; // new: DECISIONS 2026-11-21
        let bar_rect = Rect::from_min_max(rect.min, pos2(rect.min.x + bar_w, rect.max.y));
        painter.rect_filled(bar_rect, 0.0, bar_color);
    }

    let font_size = if size.y < 40.0 * scale {
        FONT_BODY * scale
    } else {
        FONT_BUTTON * scale
    };
    let pad_x = 18.0 * scale; // new: DECISIONS 2026-11-21
    painter.text(
        pos2(rect.left() + pad_x, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::new(font_size, FontFamily::Proportional),
        text_color,
    );
}

/// Top tab button for the Settings screen with a bottom rust-orange indicator when active.
pub fn tab_button(
    ui: &mut egui::Ui,
    label: &str,
    width: f32,
    scale: f32,
    selected: bool,
) -> Response {
    let height = 38.0 * scale; // new: DECISIONS 2026-11-21
    let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, true, selected, label));
    let response = response.on_hover_cursor(CursorIcon::PointingHand);

    if ui.is_rect_visible(rect) {
        let hovered = response.hovered();
        let bg = if selected {
            ACCENT_SUBTLE
        } else if hovered {
            BTN_HOVER
        } else {
            Color32::TRANSPARENT
        };
        let text_color = if selected || hovered { TEXT_PRIMARY } else { TEXT_MUTED };

        let painter = ui.painter().with_clip_rect(rect.intersect(ui.clip_rect()));
        painter.rect_filled(rect, radius(CORNER_CONTROL, scale), bg);

        if selected {
            let bar_h = (3.0 * scale).max(2.0); // new: DECISIONS 2026-11-21
            let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - bar_h), rect.max);
            painter.rect_filled(bar, 0.0, ACCENT);
        }

        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            label,
            FontId::new(FONT_BODY * scale, FontFamily::Proportional),
            text_color,
        );
    }

    response
}

/// Compact pill status badge (e.g., ACTIVE / EMPTY / DAMAGED on save cards).
pub fn status_badge(ui: &mut egui::Ui, label: &str, color: Color32, scale: f32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 38); // new: DECISIONS 2026-11-21
    Frame::NONE
        .fill(bg)
        .stroke(Stroke::new(1.0, color))
        .corner_radius(radius(3.0, scale)) // new: DECISIONS 2026-11-21
        .inner_margin(Margin::symmetric(
            (7.0 * scale).round().clamp(1.0, f32::from(i8::MAX)) as i8, // new: DECISIONS 2026-11-21
            (2.0 * scale).round().clamp(1.0, f32::from(i8::MAX)) as i8, // new: DECISIONS 2026-11-21
        ))
        .show(ui, |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(label)
                        .size(11.0 * scale) // new: DECISIONS 2026-11-21
                        .color(color)
                        .strong(),
                )
                .wrap_mode(egui::TextWrapMode::Extend),
            );
        });
}
