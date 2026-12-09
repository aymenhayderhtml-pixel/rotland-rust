//! Hood inspect panel for vehicle parts (V3).
//!
//! The game fills [`PartsPanelInfo`] from a car's (or bike's) part statuses and the bag,
//! and this draws the five bars, the selected row and the key hints.

use engine::egui::{self, Align2, Color32, FontId, Rect, Stroke, pos2, vec2};

use super::super::text::draw_outline_text;
use super::draw_progress_bar;

/// One part row on the inspect panel.
#[derive(Clone, Debug, PartialEq)]
pub struct PartRow {
    pub name: String,
    pub fraction: f32,
    /// Short state from the game, such as `OK`, `LOW`, `DEAD` or `LEAKING`.
    pub state: String,
    /// Item that replaces this part.
    pub item: String,
    /// Cheaper patch item, when the part has one.
    pub patch_item: Option<String>,
    /// True when the bag holds a part item for it.
    pub can_replace: bool,
}

/// Everything the hood inspect panel draws.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PartsPanelInfo {
    pub title: String,
    pub rows: Vec<PartRow>,
    pub selected: usize,
    pub footer: String,
}

/// Bar colour: red when broken, orange when low, green when fine.
pub fn part_colour(fraction: f32) -> Color32 {
    if fraction <= 0.01 {
        Color32::from_rgb(224, 60, 48)
    } else if fraction < 0.25 {
        Color32::from_rgb(230, 96, 54)
    } else if fraction < 0.5 {
        Color32::from_rgb(240, 186, 52)
    } else {
        Color32::from_rgb(70, 200, 84)
    }
}

/// Draws the centred inspect panel.
pub fn draw_parts_panel(painter: &egui::Painter, screen: &Rect, info: &PartsPanelInfo, scale: f32) {
    let row_h = 34.0 * scale;
    let pad = 14.0 * scale;
    let width = 330.0 * scale;
    let height = pad * 2.0 + 26.0 * scale + info.rows.len() as f32 * row_h + 22.0 * scale;
    let min = pos2(
        screen.center().x - width * 0.5,
        screen.center().y - height * 0.5,
    );
    let card = Rect::from_min_size(min, vec2(width, height));

    painter.rect_filled(
        card,
        8.0 * scale,
        Color32::from_rgba_unmultiplied(18, 20, 22, 235),
    );
    painter.rect_stroke(
        card,
        8.0 * scale,
        Stroke::new(1.5, Color32::from_rgba_unmultiplied(255, 255, 255, 55)),
        egui::StrokeKind::Inside,
    );

    draw_outline_text(
        painter,
        pos2(card.center().x, card.min.y + pad),
        Align2::CENTER_TOP,
        &info.title,
        FontId::proportional(15.0 * scale),
        Color32::WHITE,
    );

    let rows_top = card.min.y + pad + 26.0 * scale;
    for (i, row) in info.rows.iter().enumerate() {
        let y = rows_top + i as f32 * row_h;
        let row_rect = Rect::from_min_size(
            pos2(card.min.x + pad * 0.5, y),
            vec2(width - pad, row_h - 2.0 * scale),
        );
        if i == info.selected {
            painter.rect_filled(
                row_rect,
                4.0 * scale,
                Color32::from_rgba_unmultiplied(255, 255, 255, 18),
            );
            painter.rect_stroke(
                row_rect,
                4.0 * scale,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 70)),
                egui::StrokeKind::Inside,
            );
        }

        let text_x = row_rect.min.x + 6.0 * scale;
        draw_outline_text(
            painter,
            pos2(text_x, y + 3.0 * scale),
            Align2::LEFT_TOP,
            &row.name,
            FontId::proportional(12.0 * scale),
            Color32::from_rgba_unmultiplied(225, 228, 232, 255),
        );
        draw_outline_text(
            painter,
            pos2(row_rect.max.x - 6.0 * scale, y + 3.0 * scale),
            Align2::RIGHT_TOP,
            &row.state,
            FontId::proportional(11.0 * scale),
            part_colour(row.fraction),
        );

        let bar = Rect::from_min_size(
            pos2(text_x, y + 19.0 * scale),
            vec2(row_rect.width() - 12.0 * scale, 6.0 * scale),
        );
        draw_progress_bar(painter, bar, row.fraction, part_colour(row.fraction));

        let hint = if row.can_replace {
            format!("[X] {}", row.item)
        } else if let Some(patch) = &row.patch_item {
            format!("[X] {} / {}", row.item, patch)
        } else {
            format!("[X] {}", row.item)
        };
        draw_outline_text(
            painter,
            pos2(bar.max.x, bar.max.y + 1.0 * scale),
            Align2::RIGHT_TOP,
            &hint,
            FontId::proportional(9.0 * scale),
            Color32::from_rgba_unmultiplied(160, 164, 168, 255),
        );
    }

    draw_outline_text(
        painter,
        pos2(card.center().x, card.max.y - pad),
        Align2::CENTER_BOTTOM,
        &info.footer,
        FontId::proportional(10.0 * scale),
        Color32::from_rgba_unmultiplied(185, 190, 195, 255),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine::egui::Color32;

    #[test]
    fn part_colour_bands() {
        assert_eq!(
            part_colour(0.0),
            Color32::from_rgb(224, 60, 48),
            "broken is red"
        );
        assert_eq!(
            part_colour(0.1),
            Color32::from_rgb(230, 96, 54),
            "bad is orange-red"
        );
        assert_eq!(
            part_colour(0.3),
            Color32::from_rgb(240, 186, 52),
            "low is yellow"
        );
        assert_eq!(
            part_colour(0.9),
            Color32::from_rgb(70, 200, 84),
            "fine is green"
        );
    }
}
