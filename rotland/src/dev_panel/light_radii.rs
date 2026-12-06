//! F1 view of the small lights (R76): a ring on the screen for each lit light's radius, drawn over the 3D frame.
//! The lights come from `RenderState::lamp_debug` (set each frame by the render step).

use engine::egui::{self, Color32, LayerId, Pos2, Rect, Stroke};
use glam::{Mat4, Vec3};

use crate::app::state::RenderState;

const RING_COLOUR: Color32 = Color32::from_rgb(255, 180, 80);
const RING_WIDTH: f32 = 1.5;
const DOT_RADIUS: f32 = 3.0;
const RING_SEGMENTS: usize = 48;

/// Screen position (egui points) of a world point, or None when it is behind the camera.
pub(super) fn to_screen(view_proj: Mat4, p: Vec3, rect: Rect) -> Option<Pos2> {
    let c = view_proj * p.extend(1.0);
    if c.w <= 0.0 {
        return None;
    }
    let n = c.truncate() / c.w;
    Some(Pos2::new(rect.min.x + (n.x * 0.5 + 0.5) * rect.width(), rect.min.y + (0.5 - n.y * 0.5) * rect.height()))
}

/// Draws one ring per light: the centre dot and the circle the light reaches (its range on the ground plane).
/// The circle is drawn as a flat disc in the plane of the screen-facing right vector, so it is only a rough guide.
pub fn draw(ctx: &egui::Context, render: &RenderState) {
    if render.lamp_debug.is_empty() {
        return;
    }
    let rect = ctx.content_rect();
    let aspect = rect.width() / rect.height().max(1.0);
    let view_proj = render.camera.view_proj(aspect);
    let right = render.camera.forward().cross(Vec3::Y).normalize_or_zero();
    let painter = ctx.layer_painter(LayerId::background());
    for &(pos, range) in &render.lamp_debug {
        let Some(centre) = to_screen(view_proj, pos, rect) else { continue };
        painter.circle_filled(centre, DOT_RADIUS, RING_COLOUR);
        // The radius on screen: project a point `range` metres to the side of the light
        let Some(edge) = to_screen(view_proj, pos + right * range, rect) else { continue };
        let radius = (edge - centre).length();
        let stroke = Stroke::new(RING_WIDTH, RING_COLOUR);
        let points: Vec<Pos2> = (0..=RING_SEGMENTS)
            .map(|k| {
                let a = k as f32 / RING_SEGMENTS as f32 * std::f32::consts::TAU;
                centre + egui::Vec2::new(a.cos(), a.sin()) * radius
            })
            .collect();
        painter.add(egui::Shape::line(points, stroke));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centre_of_view_projects_to_middle_of_rect() {
        let rect = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(960.0, 540.0));
        let vp = Mat4::IDENTITY;
        let p = to_screen(vp, Vec3::ZERO, rect).expect("origin is in front");
        assert!((p.x - 480.0).abs() < 1e-3 && (p.y - 270.0).abs() < 1e-3, "{p:?}");
    }

    #[test]
    fn point_behind_the_camera_is_skipped() {
        let rect = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(100.0, 100.0));
        // A perspective-style row: w = -z, so a point at z = +1 is behind the eye
        let behind_eye = Mat4::from_cols(glam::Vec4::X, glam::Vec4::Y, glam::Vec4::new(0.0, 0.0, 1.0, -1.0), glam::Vec4::W);
        assert!(to_screen(behind_eye, Vec3::new(0.0, 0.0, 1.0), rect).is_none());
        assert!(to_screen(behind_eye, Vec3::new(0.0, 0.0, -1.0), rect).is_some());
    }
}
