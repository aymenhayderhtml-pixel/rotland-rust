//! F1 zombie views (R78): draws the data from `RenderState::zombie_views` over the 3D frame.
//! Circles: body radius on the ground. Arrows: flow-field direction. Colours: green near, orange far.

use engine::egui::{self, Color32, LayerId, Pos2, Stroke};
use glam::Vec3;

use super::DevPanelState;
use crate::app::state::RenderState;
use super::light_radii::to_screen;

const NEAR_COLOUR: Color32 = Color32::from_rgb(110, 220, 110);
const FAR_COLOUR: Color32 = Color32::from_rgb(255, 150, 60);
const CIRCLE_COLOUR: Color32 = Color32::from_rgb(230, 230, 230);
const ARROW_COLOUR: Color32 = Color32::from_rgb(90, 170, 255);
const CIRCLE_SEGMENTS: usize = 12;

pub fn draw(ctx: &egui::Context, render: &RenderState, state: &DevPanelState) {
    if !(state.zombie_colliders || state.zombie_flow || state.zombie_lod) {
        return;
    }
    let rect = ctx.content_rect();
    let aspect = rect.width() / rect.height().max(1.0);
    let view_proj = render.camera.view_proj(aspect);
    let right = render.camera.forward().cross(Vec3::Y).normalize_or_zero();
    let painter = ctx.layer_painter(LayerId::background());
    if state.zombie_colliders || state.zombie_lod {
        for dot in &render.zombie_views.dots {
            let Some(centre) = to_screen(view_proj, dot.pos, rect) else { continue };
            if state.zombie_lod {
                let c = if dot.far { FAR_COLOUR } else { NEAR_COLOUR };
                painter.circle_filled(centre, 3.0, c);
            }
            if let Some(edge) = to_screen(view_proj, dot.pos + right * dot.radius, rect)
                && state.zombie_colliders
            {
                let r = (edge - centre).length();
                let points: Vec<Pos2> = (0..=CIRCLE_SEGMENTS)
                    .map(|k| {
                        let a = k as f32 / CIRCLE_SEGMENTS as f32 * std::f32::consts::TAU;
                        centre + egui::Vec2::new(a.cos(), a.sin()) * r
                    })
                    .collect();
                painter.add(egui::Shape::line(points, Stroke::new(1.0, CIRCLE_COLOUR)));
            }
        }
    }
    if state.zombie_flow {
        for &(start, dir) in &render.zombie_views.arrows {
            let end = start + dir;
            if let (Some(a), Some(b)) = (to_screen(view_proj, start, rect), to_screen(view_proj, end, rect)) {
                painter.line_segment([a, b], Stroke::new(1.2, ARROW_COLOUR));
            }
        }
    }
}
