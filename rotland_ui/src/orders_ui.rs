//! V10 N4: the radial order wheel for companions and the dog.
//!
//! Display only: the wheel state (hold the key, aim, release) lives in
//! `game::orders::OrderWheel`, and the game applies the picked order.
//! Slot 0 is at the top and the slots run clockwise.

use engine::egui::{self, vec2, Align2, Color32, FontId, Pos2, Stroke, pos2};
use game::orders::SquadOrder;

/// Radius of the label ring.
pub const WHEEL_RADIUS: f32 = 96.0; // new: DECISIONS 2026-12-10 (fits 6 labels at 720p)
/// Radius of the empty middle.
pub const WHEEL_INNER_RADIUS: f32 = 30.0; // new: DECISIONS 2026-12-10
/// Extra space drawn around the ring for the background.
pub const WHEEL_PAD: f32 = 30.0; // new: DECISIONS 2026-12-10

const RING: Color32 = Color32::from_rgb(120, 130, 140);
const TEXT: Color32 = Color32::from_rgb(225, 228, 232);
const TEXT_HOT: Color32 = Color32::from_rgb(255, 236, 170);
const TITLE: Color32 = Color32::from_rgb(160, 168, 176);

/// Dark see-through backdrop behind the wheel.
fn backdrop() -> Color32 {
    Color32::from_rgba_unmultiplied(10, 12, 15, 190)
}

/// Fill behind the hovered label.
fn hot_fill() -> Color32 {
    Color32::from_rgba_unmultiplied(70, 60, 30, 220)
}

/// Centre of a slot on the ring: slot 0 at the top, clockwise.
pub fn slot_center(center: Pos2, radius: f32, slot: usize, slots: usize) -> Pos2 {
    if slots == 0 {
        return center;
    }
    let step = std::f32::consts::TAU / slots as f32;
    let angle = -std::f32::consts::FRAC_PI_2 + slot as f32 * step;
    pos2(center.x + angle.cos() * radius, center.y + angle.sin() * radius)
}

/// Draws the wheel in the middle of the screen with the hovered slot lit.
pub fn draw_order_wheel(ctx: &egui::Context, hovered: Option<usize>) {
    let screen = ctx.content_rect();
    let half = WHEEL_RADIUS + WHEEL_PAD;
    egui::Area::new(egui::Id::unique("rotland_order_wheel"))
        .order(egui::Order::Foreground)
        .fixed_pos(pos2(screen.center().x - half, screen.center().y - half))
        .interactable(false)
        .show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(half * 2.0, half * 2.0), egui::Sense::hover());
            let painter = ui.painter();
            let center = rect.center();
            let slots = SquadOrder::ALL.len();

            painter.circle_filled(center, half, backdrop());
            painter.circle_stroke(center, WHEEL_RADIUS, Stroke::new(1.5, RING));
            painter.circle_stroke(center, WHEEL_INNER_RADIUS, Stroke::new(1.0, RING));

            // One line between neighbouring slots.
            let step = std::f32::consts::TAU / slots as f32;
            for slot in 0..slots {
                let angle = -std::f32::consts::FRAC_PI_2 + (slot as f32 + 0.5) * step;
                let dir = vec2(angle.cos(), angle.sin());
                painter.line_segment(
                    [center + dir * WHEEL_INNER_RADIUS, center + dir * WHEEL_RADIUS],
                    Stroke::new(1.0, RING),
                );
            }

            for slot in 0..slots {
                let Some(order) = SquadOrder::from_slot(slot) else { continue };
                let hot = hovered == Some(slot);
                let at = slot_center(center, WHEEL_RADIUS * 0.68, slot, slots);
                if hot {
                    painter.rect_filled(
                        egui::Rect::from_center_size(at, vec2(120.0, 22.0)),
                        5.0,
                        hot_fill(),
                    );
                }
                painter.text(
                    at,
                    Align2::CENTER_CENTER,
                    order.label(),
                    FontId::proportional(if hot { 16.0 } else { 13.0 }),
                    if hot { TEXT_HOT } else { TEXT },
                );
            }

            painter.text(
                center,
                Align2::CENTER_CENTER,
                "Orders",
                FontId::proportional(13.0),
                TITLE,
            );
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_start_at_the_top_and_run_clockwise() {
        let c = pos2(100.0, 100.0);
        let top = slot_center(c, 50.0, 0, 6);
        assert!((top.x - 100.0).abs() < 0.01 && (top.y - 50.0).abs() < 0.01);
        let right_up = slot_center(c, 50.0, 1, 6);
        assert!(right_up.x > 100.0 && right_up.y < 100.0);
        let bottom = slot_center(c, 50.0, 3, 6);
        assert!((bottom.x - 100.0).abs() < 0.01 && (bottom.y - 150.0).abs() < 0.01);
        assert_eq!(slot_center(c, 50.0, 0, 0), c);
    }

    #[test]
    fn wheel_draws_with_and_without_a_hovered_slot() {
        let ctx = egui::Context::default();
        ctx.run_pass(Default::default(), |c| draw_order_wheel(c, None))
            .textures_delta
            .clear();
        ctx.run_pass(Default::default(), |c| draw_order_wheel(c, Some(2)))
            .textures_delta
            .clear();
    }
}
