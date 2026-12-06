//! F1 navmesh debug overlay (R90): draws near-plane-clipped navmesh outlines and active agent paths.

use egui::{Color32, LayerId, Stroke};
use glam::{Mat4, Vec3};

use super::light_radii::to_screen;
use super::DevPanelState;
use crate::app::state::RenderState;

const BOUNDARY_COLOUR: Color32 = Color32::from_rgb(45, 220, 235);
const SEAM_COLOUR: Color32 = Color32::from_rgb(90, 240, 130);
const PATH_COLOUR: Color32 = Color32::from_rgb(255, 210, 45);
const WAYPOINT_COLOUR: Color32 = Color32::from_rgb(255, 115, 45);
const MAX_DRAW_DIST_SQ: f32 = 34.0 * 34.0;
const NEAR_CLIP_M: f32 = 0.6;
const EDGE_LIFT_M: f32 = 0.08;
const PATH_LIFT_M: f32 = 0.24;
// data: navigation.json tileSizeM
const TILE_SIZE_M: f32 = 24.0;

fn is_tile_grid_edge(a: Vec3, b: Vec3) -> bool {
    let on_x = (a.x - b.x).abs() < 0.05 && (a.x / TILE_SIZE_M - (a.x / TILE_SIZE_M).round()).abs() < 0.005;
    let on_z = (a.z - b.z).abs() < 0.05 && (a.z / TILE_SIZE_M - (a.z / TILE_SIZE_M).round()).abs() < 0.005;
    on_x || on_z
}

/// Draws `render.nav_debug` polylines over the 3D frame when F1 `nav_paths` is active.
pub fn draw(ctx: &egui::Context, render: &RenderState, state: &DevPanelState) {
    if !state.nav_paths {
        return;
    }
    let rect = ctx.content_rect();
    let aspect = rect.width() / rect.height().max(1.0);
    let view_proj = render.camera.view_proj(aspect);
    let cam_pos = render.camera.position;
    let cam_fwd = render.camera.forward().normalize_or_zero();
    let painter = ctx.layer_painter(LayerId::background());
    let lift_edge = Vec3::Y * EDGE_LIFT_M;
    let lift_path = Vec3::Y * PATH_LIFT_M;

    for &[a, b] in &render.nav_debug.tile_links {
        draw_world_segment(&painter, view_proj, cam_pos, cam_fwd, rect, a + lift_edge, b + lift_edge, 1.5, SEAM_COLOUR);
    }

    for &[a, b] in &render.nav_debug.boundary_edges {
        if is_tile_grid_edge(a, b) {
            continue;
        }
        draw_world_segment(&painter, view_proj, cam_pos, cam_fwd, rect, a + lift_edge, b + lift_edge, 2.2, BOUNDARY_COLOUR);
    }

    for path in &render.nav_debug.agent_paths {
        for (i, w) in path.windows(2).enumerate() {
            draw_world_segment(&painter, view_proj, cam_pos, cam_fwd, rect, w[0] + lift_path, w[1] + lift_path, 3.6, PATH_COLOUR);
            if i + 1 == path.len() - 1
                && (w[1] - cam_pos).dot(cam_fwd) >= NEAR_CLIP_M
                && let Some(s) = to_screen(view_proj, w[1] + lift_path, rect)
            {
                painter.circle_filled(s, 6.0, WAYPOINT_COLOUR);
                painter.circle_stroke(s, 8.5, Stroke::new(2.0, PATH_COLOUR));
            }
        }
        for &w in path.iter().skip(1).take(path.len().saturating_sub(2)) {
            if (w - cam_pos).dot(cam_fwd) >= NEAR_CLIP_M
                && let Some(s) = to_screen(view_proj, w + lift_path, rect)
            {
                painter.circle_filled(s, 3.8, PATH_COLOUR);
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_world_segment(
    painter: &egui::Painter,
    view_proj: Mat4,
    cam_pos: Vec3,
    cam_fwd: Vec3,
    screen: egui::Rect,
    mut a: Vec3,
    mut b: Vec3,
    width: f32,
    colour: Color32,
) {
    if a.distance_squared(cam_pos) > MAX_DRAW_DIST_SQ && b.distance_squared(cam_pos) > MAX_DRAW_DIST_SQ {
        return;
    }
    let da = (a - cam_pos).dot(cam_fwd);
    let db = (b - cam_pos).dot(cam_fwd);
    if da < NEAR_CLIP_M && db < NEAR_CLIP_M {
        return;
    }
    if da < NEAR_CLIP_M {
        let t = (NEAR_CLIP_M - da) / (db - da);
        a = a.lerp(b, t);
    } else if db < NEAR_CLIP_M {
        let t = (NEAR_CLIP_M - db) / (da - db);
        b = b.lerp(a, t);
    }
    if let (Some(sa), Some(sb)) = (to_screen(view_proj, a, screen), to_screen(view_proj, b, screen)) {
        // Guard against extreme projections grazing the near plane.
        if sa.distance(sb) > screen.width() * 1.5 {
            return;
        }
        painter.line_segment([sa, sb], Stroke::new(width, colour));
    }
}
