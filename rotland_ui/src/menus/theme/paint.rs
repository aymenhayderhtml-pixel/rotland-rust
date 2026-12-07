//! Painted decorations: panel frames, accent stripes, dividers and gradients.

use engine::egui::{
    self, Color32, Frame, Mesh, Rect, Sense, Shape, Stroke, pos2, vec2,
};

use super::palette::{CORNER_PANEL, DIVIDER, PANEL_BG};
use super::scale::{margin, radius};

/// Standard dark charcoal panel frame with subtle border and scaled padding.
pub fn panel_frame(scale: f32, border_color: Color32) -> Frame {
    Frame::NONE
        .fill(PANEL_BG)
        .inner_margin(margin(24.0, scale)) // new: DECISIONS 2026-11-21
        .corner_radius(radius(CORNER_PANEL, scale))
        .stroke(Stroke::new(1.0, border_color))
}

/// Paints a crisp 3px accent stripe along the top edge of a panel rect.
pub fn paint_top_accent(ui: &egui::Ui, rect: Rect, color: Color32, scale: f32) {
    let h = (3.0 * scale).max(2.0); // new: DECISIONS 2026-11-21
    let bar = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + h));
    ui.painter().rect_filled(bar, 0.0, color);
}

/// Draws a thin horizontal separator rule across `width`.
pub fn paint_divider(ui: &mut egui::Ui, width: f32, scale: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(width, (1.0 * scale).max(1.0)), Sense::hover());
    ui.painter()
        .hline(rect.x_range(), rect.center().y, Stroke::new(1.0, DIVIDER));
}

/// Paints a smooth dark charcoal gradient over the left half of `rect`, leaving the right half clear.
pub fn paint_left_gradient(painter: &egui::Painter, rect: Rect) {
    let w = rect.width();
    // 4 vertical stops from left edge fading smoothly to transparent past the screen midpoint.
    let stops = [
        (0.00_f32, Color32::from_rgba_premultiplied(11, 13, 15, 235)), // new: DECISIONS 2026-11-21
        (0.30_f32, Color32::from_rgba_premultiplied(10, 11, 13, 204)), // new: DECISIONS 2026-11-21
        (0.46_f32, Color32::from_rgba_premultiplied(4, 5, 6, 92)),  // new: DECISIONS 2026-11-21
        (0.58_f32, Color32::from_rgba_premultiplied(0, 0, 0, 0)),   // new: DECISIONS 2026-11-21
    ];

    let mut mesh = Mesh::default();
    for (frac, color) in stops {
        let x = rect.left() + w * frac;
        mesh.vertices.push(egui::epaint::Vertex {
            pos: pos2(x, rect.top()),
            uv: egui::epaint::WHITE_UV,
            color,
        });
        mesh.vertices.push(egui::epaint::Vertex {
            pos: pos2(x, rect.bottom()),
            uv: egui::epaint::WHITE_UV,
            color,
        });
    }

    for seg in 0..(stops.len() as u32 - 1) {
        let tl = seg * 2;
        let bl = tl + 1;
        let tr = tl + 2;
        let br = tl + 3;
        mesh.indices.extend_from_slice(&[tl, tr, br, tl, br, bl]);
    }

    painter.add(Shape::mesh(mesh));
}
