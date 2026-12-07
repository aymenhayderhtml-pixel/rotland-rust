//! F1 zombie views (R78): draws the data from `RenderState::zombie_views` over the 3D frame.
//! Circles: body radius on the ground. Arrows: flow-field direction. Colours: green near, orange far.

use engine::egui::{self, Color32, LayerId, Pos2, Stroke};
use game::influence::InfluenceKind;
use glam::Vec3;

use super::DevPanelState;
use crate::app::state::RenderState;
use super::light_radii::to_screen;

use crate::zombies::debug_views::TacticRouteKind;

const NEAR_COLOUR: Color32 = Color32::from_rgb(110, 220, 110);
const FAR_COLOUR: Color32 = Color32::from_rgb(255, 150, 60);
const CIRCLE_COLOUR: Color32 = Color32::from_rgb(230, 230, 230);
const ARROW_COLOUR: Color32 = Color32::from_rgb(90, 170, 255);
const CIRCLE_SEGMENTS: usize = 12;
const SCENT_COLOUR: Color32 = Color32::from_rgb(70, 140, 255);
const NOISE_COLOUR: Color32 = Color32::from_rgb(250, 220, 60);
const KILL_COLOUR: Color32 = Color32::from_rgb(230, 50, 50);
const HERD_ROUTE_COLOUR: Color32 = Color32::from_rgb(255, 145, 50);
const HERD_LURED_COLOUR: Color32 = Color32::from_rgb(255, 65, 190);
const TACTIC_MAIN_COLOUR: Color32 = Color32::from_rgb(120, 200, 255);
const TACTIC_FLANK_COLOUR: Color32 = Color32::from_rgb(255, 220, 60);
const TACTIC_WEAK_COLOUR: Color32 = Color32::from_rgb(255, 75, 75);
const TACTIC_CLIMB_COLOUR: Color32 = Color32::from_rgb(90, 245, 150);

impl DevPanelState {
    /// Switches on the zombie F1 view called `name` ("influence", "flow", "colliders", "lod", "herd_routes", or "tactics"). Other names
    /// are ignored. Used by `--f1-view=<name>` for pictures.
    pub fn turn_on_zombie_view(&mut self, name: &str) {
        match name {
            "influence" => self.zombie_influence = true,
            "flow" => self.zombie_flow = true,
            "colliders" => self.zombie_colliders = true,
            "lod" => self.zombie_lod = true,
            "herd_routes" | "herds" => self.zombie_herd_routes = true,
            "tactics" => self.zombie_tactics = true,
            "nav" | "nav_paths" | "paths" => self.nav_paths = true,
            _ => {}
        }
    }
}

pub fn draw(ctx: &egui::Context, render: &RenderState, state: &DevPanelState) {
    if !(state.zombie_colliders
        || state.zombie_flow
        || state.zombie_lod
        || state.zombie_influence
        || state.zombie_herd_routes
        || state.zombie_tactics)
    {
        return;
    }
    let rect = ctx.content_rect();
    let aspect = rect.width() / rect.height().max(1.0);
    let view_proj = render.camera.view_proj(aspect);
    let right = render.camera.forward().cross(Vec3::Y).normalize_or_zero();
    let painter = ctx.layer_painter(LayerId::background());
    if state.zombie_colliders || state.zombie_lod {
        draw_colliders_and_lod(&painter, view_proj, rect, render, state, right);
    }
    if state.zombie_influence {
        draw_influence(&painter, view_proj, rect, render);
    }
    if state.zombie_flow {
        draw_flow(&painter, view_proj, rect, render);
    }
    if state.zombie_herd_routes {
        draw_herd_routes(&painter, view_proj, rect, render);
    }
    if state.zombie_tactics {
        draw_tactics(&painter, view_proj, rect, render);
    }
}

fn draw_colliders_and_lod(
    painter: &egui::Painter,
    view_proj: glam::Mat4,
    rect: egui::Rect,
    render: &RenderState,
    state: &DevPanelState,
    right: Vec3,
) {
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

fn draw_influence(
    painter: &egui::Painter,
    view_proj: glam::Mat4,
    rect: egui::Rect,
    render: &RenderState,
) {
    for dot in &render.zombie_views.influence {
        let Some(c) = to_screen(view_proj, dot.pos, rect) else { continue };
        let colour = match dot.kind {
            InfluenceKind::Scent => SCENT_COLOUR,
            InfluenceKind::Noise => NOISE_COLOUR,
            InfluenceKind::KillZone => KILL_COLOUR,
        };
        // faint cells stay visible: 90 at the threshold, full at value 1
        let alpha = (90.0 + dot.value.clamp(0.0, 1.0) * 165.0) as u8;
        let fill = Color32::from_rgba_unmultiplied(colour.r(), colour.g(), colour.b(), alpha);
        painter.rect_filled(egui::Rect::from_center_size(c, egui::vec2(6.0, 6.0)), 0.0, fill);
    }
}

fn draw_flow(
    painter: &egui::Painter,
    view_proj: glam::Mat4,
    rect: egui::Rect,
    render: &RenderState,
) {
    for &(start, dir) in &render.zombie_views.arrows {
        let end = start + dir;
        if let (Some(a), Some(b)) = (to_screen(view_proj, start, rect), to_screen(view_proj, end, rect)) {
            painter.line_segment([a, b], Stroke::new(1.2, ARROW_COLOUR));
        }
    }
}

fn draw_herd_routes(
    painter: &egui::Painter,
    view_proj: glam::Mat4,
    rect: egui::Rect,
    render: &RenderState,
) {
    for &(start, end) in &render.zombie_views.herd_routes {
        if let (Some(a), Some(b)) = (to_screen(view_proj, start, rect), to_screen(view_proj, end, rect)) {
            painter.line_segment([a, b], Stroke::new(2.0, HERD_ROUTE_COLOUR));
        }
    }
    for &(pos, size, lured) in &render.zombie_views.herd_markers {
        if let Some(c) = to_screen(view_proj, pos, rect) {
            let col = if lured { HERD_LURED_COLOUR } else { HERD_ROUTE_COLOUR };
            painter.circle_stroke(c, 10.0, Stroke::new(2.2, col));
            painter.text(
                c + egui::vec2(0.0, -14.0),
                egui::Align2::CENTER_BOTTOM,
                format!("Herd ({size}){}", if lured { " [LURED]" } else { "" }),
                egui::FontId::proportional(13.0),
                col,
            );
        }
    }
}

fn draw_tactics(
    painter: &egui::Painter,
    view_proj: glam::Mat4,
    rect: egui::Rect,
    render: &RenderState,
) {
    for r in &render.zombie_views.tactic_routes {
        let col = match r.kind {
            TacticRouteKind::Main => TACTIC_MAIN_COLOUR,
            TacticRouteKind::Flank => TACTIC_FLANK_COLOUR,
            TacticRouteKind::WeakWall => TACTIC_WEAK_COLOUR,
            TacticRouteKind::Climb => TACTIC_CLIMB_COLOUR,
        };
        if let Some(wp) = r.waypoint {
            if let (Some(a), Some(b)) = (to_screen(view_proj, r.from, rect), to_screen(view_proj, wp, rect)) {
                painter.line_segment([a, b], Stroke::new(1.8, col));
            }
            if let (Some(b), Some(c)) = (to_screen(view_proj, wp, rect), to_screen(view_proj, r.to, rect)) {
                painter.line_segment([b, c], Stroke::new(1.8, col));
            }
        } else if let (Some(a), Some(c)) = (to_screen(view_proj, r.from, rect), to_screen(view_proj, r.to, rect)) {
            painter.line_segment([a, c], Stroke::new(1.4, col));
        }
        if let Some(c) = to_screen(view_proj, r.to, rect) {
            painter.circle_filled(c, 3.0, col);
        }
    }
    if let Some(weak) = render.zombie_views.weakest_wall
        && let Some(c) = to_screen(view_proj, weak, rect)
    {
        painter.circle_stroke(c, 12.0, Stroke::new(2.4, TACTIC_WEAK_COLOUR));
        painter.text(
            c + egui::vec2(0.0, -16.0),
            egui::Align2::CENTER_BOTTOM,
            "WEAK WALL",
            egui::FontId::proportional(12.0),
            TACTIC_WEAK_COLOUR,
        );
    }
    for &(pos, base_n, climb_n) in &render.zombie_views.pile_spots {
        if let Some(c) = to_screen(view_proj, pos, rect) {
            painter.circle_stroke(c, 10.0, Stroke::new(2.2, TACTIC_CLIMB_COLOUR));
            painter.text(
                c + egui::vec2(0.0, -14.0),
                egui::Align2::CENTER_BOTTOM,
                format!("Pile {base_n} (+{climb_n})"),
                egui::FontId::proportional(12.0),
                TACTIC_CLIMB_COLOUR,
            );
        }
    }
}
